use std::{sync::Arc, time::{Duration, Instant}};

use ahash::AHashMap;
use winit::{
	application::ApplicationHandler as WinitApplicationHandler,
	window::{
		WindowId as WinitWindowId,
		Window as WinitWindow,
	},
	event::{
		WindowEvent as WinitWindowEvent,
		KeyEvent as WinitKeyEvent,
		ElementState as WinitElementState,
	},
	event_loop::{
		ActiveEventLoop as WinitActiveEventLoop,
		EventLoop as WinitEventLoop,
		EventLoopProxy as WinitEventLoopProxy,
	}
};

use crate::{
	abstracts::new_abstract_window::VxWindowNew, core::{
		gpu::VxGpuBackend,
		resource::VxAppResource
	}, types::{
		event::{
			VxEvent, VxEventResult, VxWindowMouseEvent, VxWindowMouseWheelEvent
		}, geometry::{VxSize, VxVec2}, input::VxKeyModifiers
	}
};

struct VxWindowContainer {
	winit_window: Arc<WinitWindow>,
	window: Box<dyn VxWindowNew>,

	last_mouse_pos: VxVec2,
	key_modifiers: VxKeyModifiers,
}

struct VxAppHandlerNew {
	resources: Option<VxAppResource>,
	windows: AHashMap<WinitWindowId, VxWindowContainer>,
	init_window_queue: Vec<Box<dyn VxWindowNew>>,
	last_frame_time: Instant,
	target_frame_duration: Duration,
	proxy: WinitEventLoopProxy<VxEvent>,
	backends: Option<VxGpuBackend>,
}

impl WinitApplicationHandler<VxEvent> for VxAppHandlerNew {
	fn resumed(&mut self, event_loop: &WinitActiveEventLoop) {
		if self.resources.is_none() {
			self.resources = Some(VxAppResource::new(self.backends))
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
				match state {
					WinitElementState::Pressed => {
						let event = VxWindowMouseEvent::new(
							window_container.last_mouse_pos,
							Some(button),
							window_container.key_modifiers,
						);
						window_container.window.handle_event(&res.gpu, &VxEvent::WindowMousePressEvent { event });
					}
					WinitElementState::Released => {
						let event = VxWindowMouseEvent::new(
							window_container.last_mouse_pos,
							Some(button),
							window_container.key_modifiers
						);
						window_container.window.handle_event(&res.gpu, &VxEvent::WindowMouseReleaseEvent { event });
					}
				}
			}
			WinitWindowEvent::CursorMoved { position, .. } => {
				let logical_pos = position.to_logical::<f32>(window_container.winit_window.scale_factor());

				let occurs_pos = VxVec2::new(logical_pos.x, logical_pos.y);
				window_container.last_mouse_pos = occurs_pos;

				let event = VxWindowMouseEvent::new(
					occurs_pos,
					None,
					window_container.key_modifiers
				);
				window_container.window.handle_event(&res.gpu, &VxEvent::WindowMouseMoveEvent { event });
			}
			WinitWindowEvent::CursorEntered { .. } => {
				window_container.window.handle_event(&res.gpu, &VxEvent::WindowMouseEnterEvent);
			}
			WinitWindowEvent::CursorLeft { .. } => {
				window_container.window.handle_event(&res.gpu, &VxEvent::WindowMouseLeaveEvent);
			}
			WinitWindowEvent::MouseWheel { delta, phase, ..} => {
				let event = VxWindowMouseWheelEvent::new(
					window_container.last_mouse_pos,
					delta.into(),
					phase.into(),
					window_container.key_modifiers
				);
				window_container.window.handle_event(&res.gpu, &VxEvent::WindowMouseWheelEvent { event });
			}

			WinitWindowEvent::RedrawRequested => {
				window_container.window.update_event(res);
			}
			WinitWindowEvent::Resized(winit_size) => {
				let new_size = VxSize::from_u32(winit_size.width, winit_size.height);
				window_container.window.handle_event(&res.gpu, &VxEvent::ResizeEvent { new_size });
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
		
	}
}


pub struct VxApplicationNew {
	event_loop: WinitEventLoop<VxEvent>,
	handler: VxAppHandlerNew,
}

impl VxApplicationNew {
	pub fn new() -> Self {
		let mut builder = WinitEventLoop::<VxEvent>::with_user_event();
		let event_loop = builder.build()
			.expect("VxApplication> new(): Failed to Create EventLoop.");
		event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);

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