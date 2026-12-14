use std::{sync::Arc, time::{Duration, Instant}};

use ahash::AHashMap;
use winit::{
	application::ApplicationHandler as WinitApplicationHandler,
	event::{
		ElementState as WinitElementState,
		WindowEvent as WinitWindowEvent,
	},
	event_loop::{
		ActiveEventLoop as WinitActiveEventLoop,
		ControlFlow as WinitControlFlow,
		EventLoop as WinitEventLoop,
		EventLoopProxy as WinitEventLoopProxy,
	},
	keyboard::{
		PhysicalKey as WinitPhysicalKey,
	},
	window::{
		Window as WinitWindow,
		WindowId as WinitWindowId,
	}
};

use crate::{
	abstracts::new_abstract_window::VxWindowNew, core::{
		gpu::VxGpuBackend,
		resource::VxAppResource
	}, types::{
		event::{
			VxEventResult, VxWindowEvent, VxWindowKeyEvent, VxWindowMouseEvent, VxWindowMouseWheelEvent, VxWindowRequest
		}, geometry::{VxSize, VxVec2}, input::{VxKey, VxKeyModifiers, VxMouseButton}
	}
};

struct VxWindowContainer {
	winit_window: Arc<WinitWindow>,
	window: Box<dyn VxWindowNew>,

	input_state: VxWindowInputState,
	scale_factor: f32,
}

struct VxWindowInputState {
	last_mouse_pos: VxVec2,
	key_modifiers: VxKeyModifiers,
}

struct VxAppHandlerNew {
	resources: Option<VxAppResource>,
	windows: AHashMap<WinitWindowId, VxWindowContainer>,
	init_window_queue: Vec<Box<dyn VxWindowNew>>,
	last_frame_time: Instant,
	target_frame_duration: Duration,
	proxy: WinitEventLoopProxy<VxWindowRequest>,
	backends: Option<VxGpuBackend>,
}

impl WinitApplicationHandler<VxWindowRequest> for VxAppHandlerNew {
	fn resumed(&mut self, event_loop: &WinitActiveEventLoop) {
		if self.resources.is_none() {
			self.resources = Some(VxAppResource::new(self.backends));
		}
	}
	fn window_event(
		&mut self,
		event_loop: &WinitActiveEventLoop,
		window_id: WinitWindowId,
		event: WinitWindowEvent,
	)
	{
		let Some(res) = &mut self.resources else { return; };
		let Some(window_container) = self.windows.get_mut(&window_id) else { return; };

		match event {
			WinitWindowEvent::MouseInput { state, button, .. } => {
				let event = VxWindowMouseEvent::new(
					window_container.input_state.last_mouse_pos,
					button.into(),
					window_container.input_state.key_modifiers,
				);
				match state {
					WinitElementState::Pressed => {
						window_container.window.handle_event(&res.gpu, VxWindowEvent::MousePressEvent { event });
					}
					WinitElementState::Released => {
						window_container.window.handle_event(&res.gpu, VxWindowEvent::MouseReleaseEvent { event });
					}
				}
			}
			WinitWindowEvent::CursorMoved { position, .. } => {
				let logical_pos = position.to_logical::<f32>(window_container.winit_window.scale_factor());

				let occurs_pos = VxVec2::new(logical_pos.x, logical_pos.y);
				window_container.input_state.last_mouse_pos = occurs_pos;

				let event = VxWindowMouseEvent::new(
					occurs_pos,
					VxMouseButton::NoButton,
					window_container.input_state.key_modifiers
				);
				window_container.window.handle_event(&res.gpu, VxWindowEvent::MouseMoveEvent { event });
			}
			WinitWindowEvent::CursorEntered { .. } => {
				window_container.window.handle_event(&res.gpu, VxWindowEvent::MouseEnterEvent);
			}
			WinitWindowEvent::CursorLeft { .. } => {
				window_container.window.handle_event(&res.gpu, VxWindowEvent::MouseLeaveEvent);
			}
			WinitWindowEvent::MouseWheel { delta, phase, ..} => {
				let event = VxWindowMouseWheelEvent::new(
					window_container.input_state.last_mouse_pos,
					delta.into(),
					phase.into(),
					window_container.input_state.key_modifiers
				);
				window_container.window.handle_event(&res.gpu, VxWindowEvent::MouseWheelEvent { event });
			}
			WinitWindowEvent::KeyboardInput { event, .. } => {
				let key = match event.physical_key {
					WinitPhysicalKey::Code(key) => VxKey::from(key),
					WinitPhysicalKey::Unidentified(_) => VxKey::Others,
				};
				let e = VxWindowKeyEvent::new(
					key,
					event.location.into(),
					event.repeat,
					window_container.input_state.key_modifiers
				);
				match event.state {
					WinitElementState::Pressed => {
						window_container.window.handle_event(&res.gpu, VxWindowEvent::KeyPressEvent { event: e });
					}
					WinitElementState::Released => {
						window_container.window.handle_event(&res.gpu, VxWindowEvent::KeyReleaseEvent { event: e });
					}
				}
			}

			WinitWindowEvent::ModifiersChanged(modifiers) => {
				window_container.input_state.key_modifiers = modifiers.state().into();
			}
			WinitWindowEvent::ThemeChanged(theme) => {
				window_container.window.handle_event(&res.gpu, VxWindowEvent::ThemeChangedEvent { new_theme: theme.into() });
			}
			WinitWindowEvent::ScaleFactorChanged { scale_factor, .. } => {
				window_container.scale_factor = scale_factor as f32;
				window_container.window.handle_event(&res.gpu, VxWindowEvent::WindowScaleFactorChanged { new_scale_factor: scale_factor as f32 });
			}
			WinitWindowEvent::Ime(ime) => {
				
			}

			WinitWindowEvent::RedrawRequested => {
				window_container.window.update_event(res);
			}
			WinitWindowEvent::Resized(winit_size) => {
				let new_size = VxSize::from_u32(winit_size.width, winit_size.height);
				window_container.window.handle_event(&res.gpu, VxWindowEvent::WindowResizedEvent { new_size });
			}
			WinitWindowEvent::CloseRequested => {
				let result = window_container.window.close_event();
				match result {
					VxEventResult::Accept => {
						self.windows.remove(&window_id);
						if self.windows.is_empty() {
							event_loop.exit();
						}
					}
					VxEventResult::Ignore => {}
				}
			}

			_ => {}
		}
	}

	fn about_to_wait(&mut self, event_loop: &WinitActiveEventLoop) {
		let now = Instant::now();
		let elapsed = now.duration_since(self.last_frame_time);
		if elapsed >= self.target_frame_duration {
			for window_container in self.windows.values_mut() {
				let has_immediate = window_container.window.has_immediate();
				if let (Some(res), Some(ctx)) = (&mut self.resources, window_container.window.context_mut()) {
					if has_immediate {
						if !ctx.check_dirty(res) {
							window_container.winit_window.request_redraw();
						}
					} else {
						ctx.check_dirty(res);
					}
				}
			}
			self.last_frame_time = now;
			event_loop.set_control_flow(WinitControlFlow::Wait);
		} else {
			let timeout = self.target_frame_duration - elapsed;
			event_loop.set_control_flow(WinitControlFlow::wait_duration(timeout));
		}
	}
}


pub struct VxApplicationNew {
	event_loop: WinitEventLoop<VxWindowRequest>,
	handler: VxAppHandlerNew,
}

impl VxApplicationNew {
	pub fn new() -> Self {
		let mut builder = WinitEventLoop::<VxWindowRequest>::with_user_event();
		let event_loop = builder.build()
			.expect("VxApplication> new(): Failed to Create EventLoop.");
		event_loop.set_control_flow(WinitControlFlow::Wait);

		let proxy = event_loop.create_proxy();

		Self {
			event_loop,
			handler: VxAppHandlerNew {
				resources: None,
				windows: AHashMap::new(),
				init_window_queue: Vec::new(),
				last_frame_time: Instant::now(),
				target_frame_duration: Duration::from_secs_f64(1.0 / 60.0),
				proxy,
				backends: None,
			}
		}
	}

	#[inline]
	pub fn with_target_frame_rate(mut self, target_frame_rate: f64) -> Self {
		self.handler.target_frame_duration = Duration::from_secs_f64(1.0 / target_frame_rate);
		self
	}
	#[inline]
	pub fn with_target_frame_duration_ms(mut self, target_frame_rate_ms: u64) -> Self {
		self.handler.target_frame_duration = Duration::from_millis(target_frame_rate_ms);
		self
	}
	#[inline]
	pub fn with_render_backend(mut self, backends: VxGpuBackend) -> Self {
		self.handler.backends = Some(backends);
		self
	}
	#[inline]
	pub fn add_window<W: VxWindowNew + 'static>(&mut self, window: W) {
		self.handler.init_window_queue.push(Box::new(window));
	}
	#[inline]
	pub fn exec(mut self) {
		self.event_loop.run_app(&mut self.handler).unwrap();
	}
}