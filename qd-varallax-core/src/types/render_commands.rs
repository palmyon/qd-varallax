
use crate::{
	core::glyph::VxFont, types::{
		color::VxColor, transform::VxMatrix3x3
	}, utils::VxTakeKeepingCapacityExt,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash, PartialOrd, Ord)]
pub enum VxRenderMode {
	#[default]
	Retained  = 0,
	Immediate = 1,
}

pub(crate) struct VxDrawTextData {
	pub(crate) text: String,
	pub(crate) font: VxFont,
	pub(crate) color: VxColor,
	pub(crate) matrix: VxMatrix3x3,
	pub(crate) z_value: VxVertexZValue,
	pub(crate) outline_color: VxColor,
	pub(crate) outline_width: f32,
	pub(crate) blur_radius: f32,
}

impl VxDrawTextData {
	#[inline]
	pub(crate) fn new(
		text: &str,
		font: VxFont,
		color: VxColor,
		matrix: VxMatrix3x3,
		outline_color: VxColor,
		outline_width: f32,
		blur_radius: f32,
	) -> Self {
		Self {
			text: text.into(),
			font,
			color,
			matrix,
			z_value: VxVertexZValue::Disable,
			outline_color,
			outline_width,
			blur_radius,
		}
	}
	#[inline]
	pub fn z_value(&self) -> i32 { self.z_value.z_value() }
	#[inline]
	pub fn is_z_enable(&self) -> bool { self.z_value != VxVertexZValue::Disable }
	#[inline]
	pub fn set_z_value(&mut self, z: i32) {
		self.z_value = VxVertexZValue::Enable { z };
	}
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum VxVertexZValue {
	#[default]
	Disable,
	Enable { z: i32 }
}
impl VxVertexZValue {
	#[inline]
	pub fn z_value(&self) -> i32 {
		match self {
			Self::Disable => 0,
			Self::Enable { z } => *z,
		}
	}
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct VxRenderModuleId(pub u32);

impl VxRenderModuleId {
	const AVOID_DUPLICATE_ID_OFFSET: u32 = 20;
	pub const VERTEX: Self = Self(0);
	pub const SDF: Self = Self(1);
	pub const TEXTURE: Self = Self(2);
	pub const GLYPH: Self = Self(3);

	pub const fn custom(id: u32) -> Self {
		Self(id + Self::AVOID_DUPLICATE_ID_OFFSET)
	}
	#[inline]
	pub const fn id(&self) -> u32 {
		self.0
	}
}

#[derive(Clone, Copy, Debug)]
pub struct VxDrawLine {
	module: VxRenderModuleId,
	index_start: u32,
	index_count: u32,
	z_value: i32,
	render_mode: VxRenderMode,
}
impl VxDrawLine {
	#[inline]
	pub fn new(module: VxRenderModuleId, index_start: u32,
		count: u32, z_value: i32, render_mode: VxRenderMode
	) -> Self {
		Self { module, index_start, index_count: count, z_value, render_mode }
	}
	#[inline]
	pub fn module_id(&self) -> VxRenderModuleId { self.module }
	#[inline]
	pub const fn start(&self) -> u32 {
		self.index_start
	}
	#[inline]
	pub const fn count(&self) -> u32 {
		self.index_count
	}
	#[inline]
	pub const fn z_value(&self) -> i32 {
		self.z_value
	}
	#[inline]
	pub const fn set_index_start(&mut self, val: u32) {
		self.index_start = val;
	}
	#[inline]
	pub const fn set_index_count(&mut self, val: u32) {
		self.index_count = val;
	}
	#[inline]
	pub const fn render_mode(&self) -> VxRenderMode {
		self.render_mode
	}
}

pub struct VxDrawLineContainer {
	draw_lines: Vec<VxDrawLine>,
	sorted: bool,
}

impl VxDrawLineContainer {
	#[inline]
	pub fn new() -> Self {
		Self {
			draw_lines: Vec::new(),
			sorted: false,
		}
	}
	#[inline]
	pub const fn is_sorted(&self) -> bool {
		self.sorted
	}
	#[inline]
	pub const fn draw_lines(&self) -> &Vec<VxDrawLine> {
		&self.draw_lines
	}
	#[inline]
	pub fn draw_lines_take(&mut self) -> Vec<VxDrawLine> {
		self.set_sorted(false);
		self.draw_lines.take_keeping_capacity()
	}
	#[inline]
	pub const fn set_sorted(&mut self, sorted: bool) {
		self.sorted = sorted;
	}
	#[inline]
	pub fn sort_if_needed(&mut self) {
		if !self.is_sorted() {
			self.draw_lines.sort_by_key(|line| {
				(line.z_value(), line.module_id().id())
			});
			self.sorted = true;
		}
	}
	#[inline]
	pub fn push(&mut self, draw_line: VxDrawLine) {
		self.draw_lines.push(draw_line);
		self.sorted = false;
	}
	#[inline]
	pub fn clear(&mut self) {
		self.draw_lines.clear();
		self.sorted = false;
	}
	#[inline]
	pub fn reserve(&mut self, additional: usize) {
		self.draw_lines.reserve(additional);
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxDirtyCheckResult {
	None,
	OnlyImmediate,
	All,
}
impl VxDirtyCheckResult {
	#[inline]
	pub fn rank(&self) -> u8 {
		match *self {
			Self::None => 0,
			Self::OnlyImmediate => 1,
			Self::All => 2
		}
	}
	#[inline]
	pub fn upgrade(&mut self) {
		match self {
			Self::OnlyImmediate => *self = Self::All,
			Self::None => *self = Self::All,
			_ => {}
		}
	}
	#[inline]
	pub fn merge(&mut self, other: Self) {
		if self.rank() < other.rank() {
			*self = other;
		}
	}
}



pub(crate) struct VxPaintShapeCommands {
	z_value: VxVertexZValue,

	vertex_len_offset: usize,
	vertex_count: usize,
	index_len_offset: usize,
	index_count: usize,
}

impl VxPaintShapeCommands {
	#[inline]
	pub(crate) fn new(
		vertex_len_offset: usize,
		vertex_count: usize,
		index_len_offset: usize,
		index_count: usize,
	) -> Self {
		Self {
			z_value: VxVertexZValue::Disable,
			vertex_len_offset,
			vertex_count,
			index_len_offset,
			index_count,
		}
	}

	pub fn set_z_value(&mut self, z: i32) {
		self.z_value = VxVertexZValue::Enable { z };
	}
	pub fn z_value(&self) -> i32 {
		match self.z_value {
			VxVertexZValue::Disable => 0,
			VxVertexZValue::Enable { z } => z
		}
	}
	pub fn is_z_enable(&self) -> bool {
		match self.z_value {
			VxVertexZValue::Disable => false,
			_ => true,
		}
	}
	pub fn index_len_offset(&self) -> usize { self.index_len_offset }
	pub fn index_count(&self) -> usize { self.index_count }
}

pub struct VxShapeRenderBuffer {
	vertex_buffer: Vec<u8>,
	vertex_count: usize,
	index_buffer: Vec<u32>,
	commands: Vec<VxPaintShapeCommands>,
}
impl VxShapeRenderBuffer {
	pub(crate) fn new() -> Self {
		Self {
			vertex_buffer: Vec::new(),
			vertex_count: 0,
			index_buffer: Vec::new(),
			commands: Vec::new(),
		}
	}

	pub fn add_shape<T: bytemuck::Pod + bytemuck::Zeroable>(&mut self, verts: &[T], index: &[u32]) {
		let vertex_bytes: &[u8] = bytemuck::cast_slice(verts);

		let command = VxPaintShapeCommands::new(
			self.vertex_buffer.len(),
			verts.len(),
			self.index_buffer.len(),
			index.len()
		);
		self.commands.push(command);

		self.vertex_buffer.extend_from_slice(vertex_bytes);
		self.index_buffer.extend(index.iter().map(|&i| i + self.vertex_count as u32));
		self.vertex_count += verts.len();
	}

	pub fn set_z_value(&mut self, z: i32) {
		let point = self.commands.partition_point(|c| c.is_z_enable());
		self.commands[point..].iter_mut().for_each(|c| c.set_z_value(z));
	}

	pub fn clear(&mut self) {
		self.vertex_buffer.clear();
		self.index_buffer.clear();
		self.vertex_count = 0;
		self.commands.clear();
	}

	#[inline]
	pub fn vertex_buffer(&self) -> &Vec<u8> { &self.vertex_buffer }
	#[inline]
	pub fn vertex_buffer_mut(&mut self) -> &mut Vec<u8> { &mut self.vertex_buffer }
	#[inline]
	pub fn index_buffer(&self) -> &Vec<u32> { &self.index_buffer }
	#[inline]
	pub fn index_buffer_mut(&mut self) -> &mut Vec<u32> { &mut self.index_buffer }
	#[inline]
	pub fn commands(&self) -> &Vec<VxPaintShapeCommands> { &self.commands }
	#[inline]
	pub fn commands_mut(&mut self) -> &mut Vec<VxPaintShapeCommands> { &mut self.commands }
	#[inline]
	pub fn is_empty(&self) -> bool { self.vertex_count == 0 }
}