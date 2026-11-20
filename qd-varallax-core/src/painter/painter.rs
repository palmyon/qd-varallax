use ahash::AHashMap;

use crate::{
	core::glyph::VxFont,
	painter::tessellate::VxTessellator,
	types::{
		color::VxColor,
		gen_vector::VxGenIndexWrapper,
		geometry::VxRect,
		render_commands::{
			VxDrawTextData,
			VxRenderModuleId,
			VxShapeRenderBuffer, 
		},
		style::VxSdfStyle,
		texture::VxTexture,
		transform::{
			VxMatrix3x3,
			VxTransform
		},
		vertex::VxAbstractVertex 
	},
	utils::VxTakeKeepingCapacityExt
};

pub struct VxPainter {
	transform_stack: Vec<VxMatrix3x3>,

	buffer: AHashMap<VxRenderModuleId, VxShapeRenderBuffer>,
	text_data: Vec<VxDrawTextData>,

	transform_count: Option<usize>,
}

impl VxPainter {
	pub(crate) fn new() -> Self {
		let mut buffer = AHashMap::new();
		buffer.insert(VxRenderModuleId::VERTEX, VxShapeRenderBuffer::new());
		buffer.insert(VxRenderModuleId::SDF, VxShapeRenderBuffer::new());
		buffer.insert(VxRenderModuleId::TEXTURE, VxShapeRenderBuffer::new());
		buffer.insert(VxRenderModuleId::GLYPH, VxShapeRenderBuffer::new());
		
		Self {
			transform_stack: vec![VxMatrix3x3::identity()],
			buffer,
			text_data: Vec::new(),
			transform_count: None,
		}
	}

	pub fn push_transform(&mut self, transform: VxTransform) {
		self.transform_stack.push(self.current_transform() * VxMatrix3x3::from_transform(transform));
	}
	pub fn pop_transform(&mut self) {
		let min_limit = self.transform_count.unwrap_or(1);
		if self.transform_stack.len() > min_limit {
			self.transform_stack.pop();
		}
	}
	pub(crate) fn record_transform(&mut self) {
		self.transform_count = Some(self.transform_stack.len());
	}
	pub(crate) fn remove_stacked_transform(&mut self) {
		if let Some(count) = self.transform_count.take() {
			self.transform_stack.truncate(count);
		}
	}

	fn current_transform(&self) -> VxMatrix3x3 {
		*self.transform_stack.last().unwrap()
	}

	fn apply_current_transform<T: VxAbstractVertex>(&self, verts: &mut [T]) {
		let matrix = self.current_transform();
		for v in verts {
			let pos = matrix.transform_point(v.to_vec2());
			v.set_pos_vec2(pos);
		}
	}

	pub(crate) fn set_vertex_z_value(&mut self, z: i32) {
		for buffer in self.buffer.values_mut() {
			buffer.set_z_value(z);
		}
		let point = self.text_data.partition_point(|data| data.is_z_enable());
		self.text_data[point..].iter_mut().for_each(|data| data.set_z_value(z));
	}

	pub(crate) fn shapes_buffer_mut(&mut self) -> &mut AHashMap<VxRenderModuleId, VxShapeRenderBuffer> {
		&mut self.buffer
	}
	pub(crate) fn take_text_data(&mut self) -> Vec<VxDrawTextData> {
		self.text_data.take_keeping_capacity()
	}
}


impl VxPainter {
	fn process_add_shape<T: VxAbstractVertex>(&mut self, verts: &[T], index: &[u32]) {
		let buffer = self.buffer.get_mut(&T::MODULE_ID);
		if let Some(buf) = buffer {
			buf.add_shape(verts, index);
		}
	}

	pub fn draw_rect(&mut self, rect: VxRect, color: VxColor) {
		let (mut verts, index) = VxTessellator::tessellate_rect(rect, color);
		self.apply_current_transform(&mut verts);

		self.process_add_shape(&verts, &index);
	}

	pub fn draw_sdf_rect(&mut self, sdf_style: VxSdfStyle) {
		let (mut verts, index) = VxTessellator::tessellate_sdf_rect(sdf_style);
		self.apply_current_transform(&mut verts);

		self.process_add_shape(&verts, &index);
	}

	pub fn draw_texture(&mut self, rect: VxRect, texture: &VxTexture, base_color: Option<VxColor>) {
		let Some(id) = texture.id() else { return; };
		let (mut verts, index) = VxTessellator::tessellate_texture(
			rect,
			base_color.unwrap_or_else(|| VxColor::rgba(1.0, 1.0, 1.0, 1.0)),
			VxRect::from_i32(0, 0, 1, 1),
			id.raw_index() as i32
		);
		self.apply_current_transform(&mut verts);

		self.process_add_shape(&verts, &index);
	}

	pub fn draw_text(
		&mut self,
		text: &str,
		font: VxFont,
		color: VxColor,
		outline_color: VxColor,
		outline_width: f32,
		blur_radius: f32,
	) {
		let matrix = self.current_transform();
		self.text_data.push(VxDrawTextData::new(
			text, font, color, matrix, outline_color, outline_width, blur_radius,
		));
	}
}