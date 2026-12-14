use std::sync::Arc;

use winit::{
	event_loop::EventLoopProxy as WinitEventLoopProxy,
	window::{
		Theme as WinitTheme,
		Window as WinitWindow,
		WindowAttributes as WinitWindowAttributes
	}
};

use crate::{
	abstracts::abstract_window::VxWindowAttributes,
	core::{
		gpu::VxGpuResource,
		new_scene::VxSceneNew,
		renderer::VxRenderer,
		resource::VxAppResource,
	},
	painter::painter::VxPainter,
	types::{
		event::{
			VxWindowEvent,
			VxWindowKeyEvent,
			VxWindowMouseEvent,
			VxWindowMouseWheelEvent,
			VxWindowRequest
		},
		prelude::*,
		render_commands::{
			VxDirtyCheckResult,
			VxRenderMode,
			VxRenderModuleId
		},
		transform::VxMatrix4x4
	}
};



struct VxWindowSurfaceContext {
	surface: wgpu::Surface<'static>,
	config: wgpu::SurfaceConfiguration,
}

impl VxWindowSurfaceContext {
	pub fn new(surface: wgpu::Surface<'static>, config: wgpu::SurfaceConfiguration) -> Self {
		Self { surface, config }
	}

	#[inline]
	pub fn update_surface_config_window_size(&mut self, new: VxSize) {
		if !new.is_empty() {
			self.config.width = new.width_u32();
			self.config.height = new.height_u32();
		}
	}

	#[inline]
	pub fn update_surface_config(&self, gpu: &VxGpuResource) {
		self.surface.configure(&gpu.device, &self.config);
	}
}


struct VxWindowRendererContext {
	renderer: VxRenderer,
	painter: VxPainter,
}

impl VxWindowRendererContext {
	fn new(renderer: VxRenderer, painter: VxPainter) -> Self {
		Self { renderer, painter }
	}
}

pub struct VxWindowContextNew {
	pub(crate) window: Arc<WinitWindow>,
	pub(crate) proxy: WinitEventLoopProxy<VxWindowRequest>,

	surface_context: VxWindowSurfaceContext,
	render_context: VxWindowRendererContext,

	scene: VxSceneNew,
	palette: VxColorPalette,
	
	next_update_mode: VxDirtyCheckResult,
	is_dirty: bool,
	window_size: VxSize,
}

impl VxWindowContextNew {
	pub fn new(gpu: &VxGpuResource, window: Arc<WinitWindow>, proxy: WinitEventLoopProxy<VxWindowRequest>) -> Self {
		let size = window.inner_size();

		let surface = gpu.instance.create_surface(window.clone())
			.expect("VxWindowContext> Critical: Failed to create_surface.");

		let caps = surface.get_capabilities(&gpu.adapter);

		let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
			wgpu::PresentMode::Mailbox
		} else {
			wgpu::PresentMode::Fifo
		};

		let config = wgpu::SurfaceConfiguration {
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
			format: wgpu::TextureFormat::Rgba8Unorm,
			width: size.width.max(1),
			height: size.height.max(1),
			present_mode,
			alpha_mode: caps.alpha_modes[0],
			view_formats: Vec::new(),
			desired_maximum_frame_latency: 1,
		};
		gpu.update_surface_config(&surface, &config);

		let theme = window.theme()
			.map(|theme| {
				match theme {
					WinitTheme::Dark => VxThemeMode::Dark,
					WinitTheme::Light => VxThemeMode::Light,
				}
			})
			.unwrap_or_else(|| VxThemeMode::Dark);

		let renderer = VxRenderer::new(gpu, &config);

		Self {
			window,
			proxy,
			surface_context: VxWindowSurfaceContext::new(surface, config),
			render_context: VxWindowRendererContext::new(renderer, VxPainter::new()),
			scene: VxSceneNew::new(),
			palette: VxColorPalette::from_theme(theme),
			next_update_mode: VxDirtyCheckResult::All,
			is_dirty: true,
			window_size: VxSize::from_u32(size.width, size.height),
		}
	}
}


impl VxWindowContextNew {
	pub(crate) fn resized_event(&mut self, gpu: &VxGpuResource, new_size: VxSize) {
		if !new_size.is_empty() {
			self.surface_context.update_surface_config_window_size(new_size);
			self.surface_context.update_surface_config(gpu);
			self.render_context.renderer.update_projection(
				gpu,
				VxMatrix4x4::orthographic(new_size)
			);
			self.window_size = new_size;
			self.scene.window_resized_event(new_size);
		}
		self.is_dirty = true;
	}

	pub fn update_event(&mut self, res: &mut VxAppResource) {
		match self.next_update_mode {
			VxDirtyCheckResult::All => {
				self.scene.paint_event(res, &mut self.render_context.painter, &self.palette);
				self.take_and_set_vertices_to_renderer(res, VxRenderMode::Retained);
				self.scene.immediate_paint_event(&mut self.render_context.painter);
				self.take_and_set_vertices_to_renderer(res, VxRenderMode::Immediate);
			}
			VxDirtyCheckResult::OnlyImmediate => {
				self.scene.immediate_paint_event(&mut self.render_context.painter);
				self.take_and_set_vertices_to_renderer(res, VxRenderMode::Immediate);

			}
			_ => { return; }
		}
		self.next_update_mode = VxDirtyCheckResult::None;

		self.render_context.renderer.render(res, &self.surface_context.surface);
	}

	fn take_and_set_vertices_to_renderer(&mut self, res: &mut VxAppResource, render_mode: VxRenderMode) {
		self.render_context.renderer.prepare_render(render_mode);

		let mut is_update_texture = false;
		for data in self.render_context.painter.take_text_data() {
			is_update_texture |= res.fonts.generate_glyph_vertex_new(
				&res.gpu,
				&data,
				self.render_context.painter.shapes_buffer_mut().get_mut(&VxRenderModuleId::GLYPH).unwrap()
			);
		}
		if is_update_texture {
			res.fonts.update_bind_group(&res.gpu);
		}
		for (&module_id, buffer) in self.render_context.painter.shapes_buffer_mut() {
			self.render_context.renderer.set_vertices(&res.gpu, render_mode, module_id, buffer);
		}
	}

	pub(crate) fn check_dirty(&mut self, res: &mut VxAppResource) -> bool {
		let dirty = self.scene.check_dirty(res);
		if dirty != VxDirtyCheckResult::None || self.is_dirty {
			self.next_update_mode = if self.is_dirty { VxDirtyCheckResult::All } else { dirty };
			self.is_dirty = false;
			self.window.request_redraw();
			true
		} else {
			false
		}
	}
}

impl VxWindowContextNew {
	#[inline]
	pub fn scale_factor(&self) -> f32 {
		self.window.scale_factor() as f32
	}
	#[inline]
	pub fn scene(&self) -> &VxSceneNew {
		&self.scene
	}
	#[inline]
	pub fn scene_mut(&mut self) -> &mut VxSceneNew {
		&mut self.scene
	}
	#[inline]
	pub fn theme(&self) -> VxThemeMode {
		self.window.theme()
			.map(|theme| {
				match theme {
					winit::window::Theme::Dark => VxThemeMode::Dark,
					winit::window::Theme::Light => VxThemeMode::Light,
				}
			})
			.unwrap_or_else(|| VxThemeMode::Dark)
	}
	
	#[inline]
	pub fn set_dirty(&mut self, dirty: bool) {
		self.is_dirty = dirty;
		self.next_update_mode = VxDirtyCheckResult::All;
	}
	#[inline]
	pub fn set_theme(&mut self, theme: VxThemeMode) {
		if self.palette.theme() == theme { return; }
		self.palette = VxColorPalette::from_theme(theme);
		self.set_dirty(true);
	}
}


pub trait VxWindowAccessorNew: std::any::Any {
	fn context(&self) -> Option<&VxWindowContextNew>;
	fn context_mut(&mut self) -> Option<&mut VxWindowContextNew>;
	fn set_context(&mut self, ctx: VxWindowContextNew);
	fn window_attr(&self) -> &VxWindowAttributes;
	fn create_window_attr(&self) -> WinitWindowAttributes {
		self.window_attr().create_window_attr()
	}
}

pub trait VxWindowNew: VxWindowAccessorNew {
	fn init_event(&mut self);
	fn has_immediate(&self) -> bool {
		self.context()
			.map(|ctx| ctx.scene.has_immediate_widget())
			.unwrap_or_else(|| false)
	}
	
	fn update_event(&mut self, res: &mut VxAppResource) {
		if let Some(ctx) = self.context_mut() {
			ctx.update_event(res);
		}
	}

	fn handle_event(&mut self, gpu: &VxGpuResource, event: VxWindowEvent) {
		match event {
			VxWindowEvent::MousePressEvent { event } => {
				let result = self.mouse_press_event(event);
				if let Some(ctx) = self.context_mut() {
					match result {
						VxEventResult::Accept => {
							ctx.scene.mouse_press_event(event);
						},
						VxEventResult::Ignore => {}
					}
				}
			}
			VxWindowEvent::MouseReleaseEvent { event } => {
				let result = self.mouse_release_event(event);
				if let Some(ctx) = self.context_mut() {
					match result {
						VxEventResult::Accept => {
							ctx.scene.mouse_release_event(event);
						},
						VxEventResult::Ignore => {}
					}
				}
			}
			VxWindowEvent::MouseMoveEvent { event } => {
				let result = self.mouse_move_event(event);
				if let Some(ctx) = self.context_mut() {
					match result {
						VxEventResult::Accept => {
							ctx.scene.mouse_move_event(event);
						},
						VxEventResult::Ignore => {}
					}
				}
			}
			VxWindowEvent::MouseEnterEvent => {
				self.mouse_enter_event();
			}
			VxWindowEvent::MouseLeaveEvent => {
				self.mouse_leave_event();
			}
			VxWindowEvent::MouseWheelEvent { event } => {
				let result = self.mouse_wheel_event(event);
				if let Some(ctx) = self.context_mut() {
					match result {
						VxEventResult::Accept => {
							ctx.scene.mouse_wheel_event(event);
						},
						VxEventResult::Ignore => {}
					}
				}
			}
			VxWindowEvent::KeyPressEvent { event } => {
				let result = self.key_press_event(event);
				if let Some(ctx) = self.context_mut() {
					match result {
						VxEventResult::Accept => {
							ctx.scene.key_press_event(event);
						}
						VxEventResult::Ignore => {}
					}
				}
			}
			VxWindowEvent::KeyReleaseEvent { event } => {
				let result = self.key_release_event(event);
				if let Some(ctx) = self.context_mut() {
					match result {
						VxEventResult::Accept => {
							ctx.scene.key_release_event(event);
						}
						VxEventResult::Ignore => {}
					}
				}
			}
			VxWindowEvent::ThemeChangedEvent { new_theme } => {
				let result = self.theme_changed_event(new_theme);
				if let Some(ctx) = self.context_mut() {
					match result {
						VxEventResult::Accept => {
							ctx.set_theme(new_theme);
						},
						VxEventResult::Ignore => {}
					}
				}
			}
			VxWindowEvent::WindowScaleFactorChanged { new_scale_factor } => {
				self.scale_factor_changed_event(new_scale_factor);
			}
			VxWindowEvent::WindowResizedEvent { new_size } => {
				self.resize_event(new_size);
				if let Some(ctx) = self.context_mut() {
					ctx.resized_event(gpu, new_size);
				}
			}
		}
	}

	fn mouse_press_event(&mut self, event: VxWindowMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn mouse_release_event(&mut self, event: VxWindowMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn mouse_move_event(&mut self, event: VxWindowMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn mouse_enter_event(&mut self) {}
	fn mouse_leave_event(&mut self) {}
	fn mouse_wheel_event(&mut self, event: VxWindowMouseWheelEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn key_press_event(&mut self, event: VxWindowKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn key_release_event(&mut self, event: VxWindowKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}

	fn theme_changed_event(&mut self, new_theme: VxThemeMode) -> VxEventResult {
		let _ = new_theme;
		VxEventResult::Accept
	}
	fn resize_event(&mut self, new_size: VxSize) {
		let _ = new_size;
	}
	fn scale_factor_changed_event(&mut self, new_factor: f32) {
		let _ = new_factor;
	}
	fn show_event(&mut self) {}
	fn close_event(&mut self) -> VxEventResult {
		VxEventResult::Accept	
	}
}