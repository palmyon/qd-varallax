use std::sync::Arc;

use winit::{
	event_loop::EventLoopProxy as WinitEventLoopProxy, window::{
		Theme as WinitTheme, Window as WinitWindow,
		WindowAttributes as WinitWindowAttributes
	}
};

use crate::{
	abstracts::abstract_window::VxWindowAttributes, core::{
		gpu::VxGpuResource, renderer::VxRenderer, resource::VxAppResource, scene::VxScene
	}, painter::painter::VxPainter, types::{
		event::VxWindowEvent, prelude::*, render_commands::{VxDirtyCheckResult, VxRenderMode, VxRenderModuleId}, transform::VxMatrix4x4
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
	pub(crate) proxy: WinitEventLoopProxy<VxEvent>,

	surface_context: VxWindowSurfaceContext,
	render_context: VxWindowRendererContext,

	scene: VxScene,
	palette: VxColorPalette,
	
	next_update_mode: VxDirtyCheckResult,
	is_dirty: bool,
	window_size: VxSize,
}

impl VxWindowContextNew {
	pub fn new(gpu: &VxGpuResource, window: Arc<WinitWindow>, proxy: WinitEventLoopProxy<VxEvent>) -> Self {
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
			scene: VxScene::new(),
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
			self.scene.resized_event(new_size);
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

		for data in self.render_context.painter.take_text_data() {
			res.fonts.generate_glyph_vertex_new(
				&res.gpu,
				&data,
				self.render_context.painter.shapes_buffer_mut().get_mut(&VxRenderModuleId::GLYPH).unwrap()
			);
		}
		for (&module_id, buffer) in self.render_context.painter.shapes_buffer_mut() {
			self.render_context.renderer.set_vertices(&res.gpu, render_mode, module_id, buffer);
		}
	}
}

impl VxWindowContextNew {
	#[inline]
	pub fn scale_factor(&self) -> f32 {
		self.window.scale_factor() as f32
	}
	#[inline]
	pub fn scene(&self) -> &VxScene {
		&self.scene
	}
	#[inline]
	pub fn scene_mut(&mut self) -> &mut VxScene {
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

	fn handle_event(&mut self, gpu: &VxGpuResource, event: &VxEvent) {
		match event {
			VxEvent::MousePressEvent { event } => {
				let result = self.mouse_press_event(event);
				match result {
					VxEventResult::Accept => {
						let Some(ctx) = self.context_mut() else { return; };
						ctx.scene_mut().mouse_press_event(event);
					}
					_ => {}
				}
			}
			VxEvent::MouseReleaseEvent { event } => {
				let result = self.mouse_release_event(event);
				match result {
					VxEventResult::Accept => {
						let Some(ctx) = self.context_mut() else { return; };
						ctx.scene_mut().mouse_release_event(event);
					}
					_ => {}
				}
			}
			VxEvent::MouseMoveEvent { event } => {
				let result = self.mouse_move_event(event);
				match result {
					VxEventResult::Accept => {
						let Some(ctx) = self.context_mut() else { return; };
						ctx.scene_mut().mouse_move_event(event);
					}
					_ => {}
				}
			}
			VxEvent::MouseWheelEvent { event } => {
				let result = self.mouse_wheel_event(event);
				match result {
					VxEventResult::Accept => {
						let Some(ctx) = self.context_mut() else { return; };
						ctx.scene_mut().mouse_wheel_event(event);
					}
					_ => {}
				}
			}
			VxEvent::KeyPressedEvent { event } => {
				let result = self.key_press_event(event);
				match result {
					VxEventResult::Accept => {
						let Some(ctx) = self.context_mut() else { return; };
						ctx.scene_mut().key_press_event(event);
					}
					_ => {}
				}
			}
			VxEvent::KeyReleasedEvent { event } => {
				let result = self.key_release_event(event);
				match result {
					VxEventResult::Accept => {
						let Some(ctx) = self.context_mut() else { return; };
						ctx.scene_mut().key_release_event(event);
					}
					_ => {}
				}
			}
			VxEvent::ResizeEvent { new_size } => {
				if let Some(ctx) = self.context_mut() {
					ctx.resized_event(gpu, *new_size);
				}
				let result = self.resize_event(*new_size);
				match result {
					VxEventResult::Accept => {
						let Some(ctx) = self.context_mut() else { return; };
						ctx.scene_mut().resized_event(*new_size);
					}
					_ => {}
				}
			}
		}
	}

	fn mouse_press_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn mouse_release_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn mouse_move_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn mouse_wheel_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn key_press_event(&mut self, event: &VxKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}
	fn key_release_event(&mut self, event: &VxKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Accept
	}

	fn resize_event(&mut self, new_size: VxSize) -> VxEventResult {
		let _ = new_size;
		VxEventResult::Accept
	}
	fn show_event(&mut self) {}
	fn close_event(&mut self) -> VxEventResult {
		VxEventResult::Accept	
	}
}