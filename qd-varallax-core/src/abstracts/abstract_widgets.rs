use std::{ops::{Deref, DerefMut}, rc::Rc};

use derive_more::Debug;

use crate::{
	abstracts::abstract_layouts::{VxBoundingRectCreator, VxBoxLayout, VxLayoutSizeConstraints, VxLayoutSizePolicy, VxSizePolicy}, core::{
		gpu::VxGpuResource, scene::VxHbvhAffiliation, systems::VxTextureSystem,
	}, painter::painter::VxPainter, types::{
		event::{
			VxEventResult,
			VxKeyEvent,
			VxMouseEvent
		}, gen_vector::{
			VxGenIndex, VxGenIndexWrapper
		}, geometry::{
			VxRect,
			VxSize,
			VxVec2
		}, input::VxInputState, render_commands::VxRenderMode, style::VxColorPalette, transform::{
			VxAngle,
			VxTransform
		}
	}, vx_signal
};



#[derive(Hash, Copy, Clone, PartialEq, Eq, Debug)]
pub struct VxWidgetId {
	id: VxGenIndex,
}

impl VxWidgetId {
	#[inline]
	pub fn new(id: VxGenIndex) -> Self {
		Self { id }
	}
	#[inline]
	pub fn id(&self) -> VxGenIndex {
		self.id
	}
}

impl VxGenIndexWrapper for VxWidgetId {
	#[inline]
	fn new_invalid() -> Self {
		Self { id: VxGenIndex::new_invalid() }
	}
	#[inline]
	fn is_valid(&self) -> bool {
		self.id.is_valid()
	}
	#[inline]
	fn raw_index(&self) -> usize {
		self.id.raw_index()
	}
	#[inline]
	fn raw_index_u32(&self) -> u32 {
		self.id.raw_index_u32()
	}
	#[inline]
	fn as_gen_index(&self) -> VxGenIndex {
		self.id.as_gen_index()
	}
}

#[derive(Hash, Clone, Copy, PartialEq, Eq, Debug)]
pub struct VxWidgetHandler<W: VxWidget> {
	id: VxWidgetId,
	_marker: std::marker::PhantomData<W>
}
impl<W: VxWidget> Deref for VxWidgetHandler<W> {
	type Target = VxWidgetId;
	fn deref(&self) -> &Self::Target {
		&self.id
	}
}
impl<W: VxWidget> DerefMut for VxWidgetHandler<W> {
	fn deref_mut(&mut self) -> &mut Self::Target {
		&mut self.id
	}
}

impl<W: VxWidget> VxWidgetHandler<W> {
	#[inline]
	pub fn new(id: VxWidgetId) -> Self {
		Self {
			id,
			_marker: std::marker::PhantomData,
		}
	}
	#[inline]
	pub fn id(&self) -> VxWidgetId { self.id }
}


#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxDirtyFlag {
	RequestRepaint,
	RequestUpdateLayout,

	PositionChanged,
	RotationChanged,
	ScaleChanged,
	CenterPivotChanged,
	TransformChanged,

	ParentWidgetChanged { before: VxWidgetId },
	ChildWidgetAdded,
	HbvhHierarchyChanged { before: VxHbvhHierarchy },
	RenderModeChanged { before: VxRenderMode },

	RebuildAll
}
impl VxDirtyFlag {
	pub const fn priority(&self) -> u8 {
		match *self {
			Self::RequestRepaint => 0,
			Self::RequestUpdateLayout => 2,
			Self::PositionChanged => 2,
			Self::RotationChanged => 2,
			Self::ScaleChanged => 2,
			Self::CenterPivotChanged => 2,
			Self::TransformChanged => 3,
			Self::ParentWidgetChanged {..} => 4,
			Self::ChildWidgetAdded => 4,
			Self::HbvhHierarchyChanged {..} => 4,
			Self::RenderModeChanged { .. } => 5,
			Self::RebuildAll => u8::MAX,
		}
	}

	pub fn merge(&mut self, other: Self) {
		if self.priority() <= other.priority() && *self != other {
			self.upgrade();
		}
	}

	pub fn upgrade(&mut self) {
		match *self {
			Self::RequestRepaint | Self::RequestUpdateLayout => *self = Self::TransformChanged,
			Self::PositionChanged | Self::RotationChanged | Self::ScaleChanged | Self::CenterPivotChanged => *self = Self::TransformChanged,
			Self::TransformChanged => *self = Self::RebuildAll,
			Self::ParentWidgetChanged {..} | Self::ChildWidgetAdded |
			Self::HbvhHierarchyChanged {..} | Self::RenderModeChanged { .. } => *self = Self::RebuildAll,
			Self::RebuildAll => {}
		}
	}
}

#[derive(Clone)]
pub struct VxDirtyCommandSender {
	handler: Rc<dyn Fn(VxWidgetId, VxDirtyFlag)>,
}
impl VxDirtyCommandSender {
	#[inline]
	pub fn new(handler: impl Fn(VxWidgetId, VxDirtyFlag) + 'static) -> Self {
		Self { handler: Rc::new(handler) }
	}
	#[inline]
	pub fn mark_dirty(&self, id: VxWidgetId, dirty_flag: VxDirtyFlag) {
		(self.handler)(id, dirty_flag);
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum VxHbvhHierarchy {
	#[default]
	Flat,
	Parent,
	Child,
}

#[derive(Clone, Copy, Debug)]
pub struct VxWidgetGeometryContext {
	local_transform: VxTransform,
	absolute_tranform: VxTransform,
	z_value: i32,
	bounding_rect: VxRect,
	layout_rect: VxRect,
}
impl VxWidgetGeometryContext {
	pub fn new() -> Self {
		Self {
			local_transform: VxTransform::default(),
			absolute_tranform: VxTransform::default(),
			z_value: 0,
			bounding_rect: VxRect::default(),
			layout_rect: VxRect::default(),
		}
	}
	#[inline]
	pub const fn local_transform(&self) -> VxTransform { self.local_transform }
	#[inline]
	pub const fn absolute_transform(&self) -> VxTransform { self.absolute_tranform }
	#[inline]
	pub const fn z_value(&self) -> i32 { self.z_value }
	#[inline]
	pub const fn bounding_rect(&self) -> VxRect { self.bounding_rect }
	#[inline]
	pub const fn layout_rect(&self) -> VxRect { self.layout_rect }
	#[inline]
	pub const fn set_local_transform(&mut self, transform: VxTransform) { self.local_transform = transform; }
	#[inline]
	pub const fn set_absolute_transform(&mut self, transform: VxTransform) { self.absolute_tranform = transform; }
	#[inline]
	pub const fn set_z_value(&mut self, z: i32) { self.z_value = z; }
	#[inline]
	pub const fn set_bounding_rect(&mut self, rect: VxRect) { self.bounding_rect = rect; }
	#[inline]
	pub const fn set_layout_rect(&mut self, rect: VxRect) { self.layout_rect = rect; }

	#[inline]
	pub fn transform_mut(&mut self) -> &mut VxTransform { &mut self.local_transform }
	#[inline]
	pub fn absolute_transform_mut(&mut self) -> &mut VxTransform { &mut self.absolute_tranform }
}

#[derive(Clone, Copy, Debug)]
pub struct VxWidgetFlagContext {
	visible: bool,
	block_dirty: bool,
	block_signal: bool,
	is_enabled: bool,
	hbvh_hierarchy: VxHbvhHierarchy,
	update_mode: VxRenderMode,
}
impl VxWidgetFlagContext {
	pub fn new() -> Self {
		Self {
			visible: true,
			block_dirty: false,
			block_signal: false,
			is_enabled: true,
			hbvh_hierarchy: VxHbvhHierarchy::Flat,
			update_mode: VxRenderMode::Retained,
		}
	}
	#[inline]
	pub const fn is_visible(&self) -> bool { self.visible }
	#[inline]
	pub const fn is_block_dirty(&self) -> bool { self.block_dirty }
	#[inline]
	pub const fn is_block_signal(&self) -> bool { self.block_signal }
	#[inline]
	pub const fn is_enabled(&self) -> bool { self.is_enabled }
	#[inline]
	pub const fn hbvh_hierarchy(&self) -> VxHbvhHierarchy { self.hbvh_hierarchy }
	#[inline]
	pub const fn update_mode(&self) -> VxRenderMode { self.update_mode }
	#[inline]
	pub const fn set_visible(&mut self, visible: bool) { self.visible = visible; }
	#[inline]
	pub const fn set_block_dirty(&mut self, block: bool) { self.block_dirty = block; }
	#[inline]
	pub const fn set_block_signal(&mut self, block: bool) { self.block_signal = block; }
	#[inline]
	pub const fn set_enabled(&mut self, enabled: bool) { self.is_enabled = enabled; }
	#[inline]
	pub const fn set_hbvh_hierarchy(&mut self, hierarchy: VxHbvhHierarchy) { self.hbvh_hierarchy = hierarchy; }
	#[inline]
	pub const fn set_update_mode(&mut self, mode: VxRenderMode) { self.update_mode = mode; }
}


pub struct VxWidgetContext {
	id: Option<VxWidgetId>,
	parent: Option<VxWidgetId>,
	children: Vec<VxWidgetId>,
	children_widgets: Vec<Box<dyn VxWidget>>,
	hbvh_affiliation: VxHbvhAffiliation<VxWidgetId>,
	geometry: VxWidgetGeometryContext,
	flags: VxWidgetFlagContext,
	dirty_command_sender: Option<VxDirtyCommandSender>,

	size_policy: VxLayoutSizePolicy,
}

impl VxWidgetContext {
	pub fn new(parent: Option<VxWidgetId>) -> Self {
		Self {
			id: None,
			parent,
			children: Vec::new(),
			children_widgets: Vec::new(),
			hbvh_affiliation: VxHbvhAffiliation::Flat,
			geometry: VxWidgetGeometryContext::new(),
			flags: VxWidgetFlagContext::new(),
			dirty_command_sender: None,
			size_policy: VxLayoutSizePolicy::new(VxSizePolicy::Preferred, VxSizePolicy::Preferred)
		}
	}

	#[inline]
	pub const fn widget_id(&self) -> Option<VxWidgetId> { self.id }
	#[inline]
	pub const fn parent(&self) -> Option<VxWidgetId> { self.parent }
	#[inline]
	pub const fn children(&self) -> &Vec<VxWidgetId> { &self.children }
	#[inline]
	pub const fn children_widgets(&self) -> &Vec<Box<dyn VxWidget>> { &self.children_widgets }
	#[inline]
	pub const fn hbvh_affiliation(&self) -> VxHbvhAffiliation<VxWidgetId> { self.hbvh_affiliation }
	#[inline]
	pub const fn geometry_context(&self) -> &VxWidgetGeometryContext { &self.geometry }
	#[inline]
	pub const fn flags_context(&self) -> VxWidgetFlagContext { self.flags }
	#[inline]
	pub const fn size_policy(&self) -> VxLayoutSizePolicy { self.size_policy }
	#[inline]
	pub fn horizontal_size_policy(&self) -> VxSizePolicy { self.size_policy.horizontal_policy() }
	#[inline]
	pub fn vertical_size_policy(&self) -> VxSizePolicy { self.size_policy.vertical_policy() }

	pub fn set_parent(&mut self, parent: VxWidgetId) {
		if self.parent == Some(parent) { return; }
		let before = self.parent.unwrap_or_else(|| VxWidgetId::new_invalid());
		self.parent = Some(parent);
		self.set_dirty(VxDirtyFlag::ParentWidgetChanged { before });
	}

	pub fn set_size_policy(&mut self, policy: VxLayoutSizePolicy) {
		if self.size_policy == policy { return; }
		self.size_policy = policy;
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
	pub fn set_horizontal_size_policy(&mut self, policy: VxSizePolicy) {
		if self.size_policy.horizontal_policy() == policy { return; }
		self.size_policy.set_horizontal_size_policy(policy);
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
	pub fn set_vertical_size_policy(&mut self, policy: VxSizePolicy) {
		if self.size_policy.vertical_policy() == policy { return; }
		self.size_policy.set_vertical_size_policy(policy);
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
}

impl VxWidgetContext {
	#[inline]
	pub const fn local_transform(&self) -> VxTransform { self.geometry.local_transform() }
	#[inline]
	pub const fn absolute_transform(&self) -> VxTransform { self.geometry.absolute_transform() }
	#[inline]
	pub const fn local_pos(&self) -> VxVec2 { self.local_transform().pos() }
	#[inline]
	pub const fn local_rotation(&self) -> VxAngle { self.local_transform().rotation() }
	#[inline]
	pub const fn local_scale(&self) -> VxSize { self.local_transform().scale() }
	#[inline]
	pub const fn local_center_pivot(&self) -> VxVec2 { self.local_transform().pivot() }
	#[inline]
	pub const fn absolute_pos(&self) -> VxVec2 { self.absolute_transform().pos() }
	#[inline]
	pub const fn absolute_rotation(&self) -> VxAngle { self.absolute_transform().rotation() }
	#[inline]
	pub const fn absolute_scale(&self) -> VxSize { self.absolute_transform().scale() }
	#[inline]
	pub const fn absolute_center_pivot(&self) -> VxVec2 { self.absolute_transform().pivot() }
	#[inline]
	pub const fn z_value(&self) -> i32 { self.geometry.z_value() }
	#[inline]
	pub const fn bounding_rect(&self) -> VxRect { self.geometry.bounding_rect() }
	#[inline]
	pub const fn layout_rect(&self) -> VxRect { self.geometry.layout_rect() }

	pub fn set_local_transform(&mut self, transform: VxTransform) {
		if self.local_transform() == transform { return; }
		self.geometry.set_local_transform(transform);
		self.set_dirty(VxDirtyFlag::TransformChanged);
	}
	pub fn set_local_pos(&mut self, pos: VxVec2) {
		if self.local_pos() == pos { return; }
		self.geometry.local_transform().set_pos(pos);
		self.set_dirty(VxDirtyFlag::PositionChanged);
	}
	pub fn set_local_rotation(&mut self, rotation: VxAngle) {
		if self.local_rotation() == rotation { return; }
		self.geometry.local_transform().set_rotation(rotation);
		self.set_dirty(VxDirtyFlag::RotationChanged);
	}
	pub fn set_local_scale(&mut self, scale: VxSize) {
		if self.local_scale() == scale { return; }
		self.geometry.local_transform().set_scale(scale);
		self.set_dirty(VxDirtyFlag::ScaleChanged);
	}
	pub fn set_local_center_pivot(&mut self, pivot: VxVec2) {
		if self.local_center_pivot() == pivot { return; }
		self.geometry.local_transform().set_center_pivot(pivot);
		self.set_dirty(VxDirtyFlag::CenterPivotChanged);
	}
	pub(crate) fn set_absolute_transform(&mut self, transform: VxTransform) {
		if self.absolute_transform() == transform { return; }
		self.geometry.set_absolute_transform(transform);
	}
	pub(crate) fn set_absolute_pos(&mut self, pos: VxVec2) {
		if self.absolute_pos() == pos { return; }
		self.geometry.absolute_transform().set_pos(pos);
	}
	pub(crate) fn set_absolute_rotation(&mut self, rotation: VxAngle) {
		if self.absolute_rotation() == rotation { return; }
		self.geometry.absolute_transform().set_rotation(rotation);
	}
	pub(crate) fn set_absolute_scale(&mut self, scale: VxSize) {
		if self.absolute_scale() == scale { return; }
		self.geometry.absolute_transform().set_scale(scale);
	}
	pub(crate) fn set_absolute_center_pivot(&mut self, pivot: VxVec2) {
		if self.absolute_center_pivot() == pivot { return; }
		self.geometry.absolute_transform().set_center_pivot(pivot);
	}
	pub fn set_z_value(&mut self, z: i32) {
		if self.z_value() == z { return; }
		self.geometry.set_z_value(z);
		self.set_dirty(VxDirtyFlag::RequestRepaint);
	}
	pub fn set_bounding_rect(&mut self, rect: VxRect) {
		if self.bounding_rect() == rect { return; }
		self.geometry.set_bounding_rect(rect);
	}
	pub(crate) fn set_layout_rect(&mut self, rect: VxRect) {
		if self.layout_rect() == rect { return; }
		self.geometry.set_layout_rect(rect);
	}
}

impl VxWidgetContext {
	#[inline]
	pub const fn is_visible(&self) -> bool { self.flags.is_visible() }
	#[inline]
	pub const fn is_block_dirty(&self) -> bool { self.flags.is_block_dirty() }
	#[inline]
	pub const fn is_block_signal(&self) -> bool { self.flags.is_block_signal() }
	#[inline]
	pub const fn is_enabled(&self) -> bool { self.flags.is_enabled() }
	#[inline]
	pub const fn hbvh_hierarchy(&self) -> VxHbvhHierarchy { self.flags.hbvh_hierarchy() }
	#[inline]
	pub const fn update_mode(&self) -> VxRenderMode { self.flags.update_mode() }
	#[inline]
	pub fn is_immediate(&self) -> bool { self.update_mode() == VxRenderMode::Immediate }
	#[inline]
	pub fn is_retained(&self) -> bool { self.update_mode() == VxRenderMode::Retained }

	#[inline]
	pub fn set_visible(&mut self, visible: bool) {
		if self.is_visible() == visible { return; }
		self.flags.set_visible(visible);
		self.set_dirty(VxDirtyFlag::RequestRepaint);
	}
	#[inline]
	pub const fn set_block_dirty(&mut self, block: bool) { self.flags.set_block_dirty(block); }
	#[inline]
	pub const fn set_block_signal(&mut self, block: bool) { self.flags.set_block_signal(block); }
	#[inline]
	pub fn set_enabled(&mut self, enabled: bool) {
		if self.is_enabled() == enabled { return; }
		self.flags.set_enabled(enabled);
		self.set_dirty(VxDirtyFlag::RequestRepaint);
	}
	#[inline]
	pub fn set_hbvh_hierarchy(&mut self, hierarchy: VxHbvhHierarchy) {
		if self.hbvh_hierarchy() == hierarchy { return; }
		let before = self.flags.hbvh_hierarchy();
		self.flags.set_hbvh_hierarchy(hierarchy);
		self.set_dirty(VxDirtyFlag::HbvhHierarchyChanged { before });
	}
	#[inline]
	pub const fn set_update_mode(&mut self, mode: VxRenderMode) { self.flags.set_update_mode(mode); }
}

impl VxWidgetContext {
	#[inline]
	pub fn set_dirty(&self, flag: VxDirtyFlag) {
		if self.is_block_dirty() { return; }
		if let (Some(id), Some(sender)) = (self.id, &self.dirty_command_sender) {
			sender.mark_dirty(id, flag);
		}
	}
	#[inline]
	pub fn take_children_widgets(&mut self) -> Vec<Box<dyn VxWidget>> { std::mem::take(&mut self.children_widgets) }
	#[inline]
	pub fn add_child_widget<W: VxWidget>(&mut self, child: W) {
		self.add_child_widget_box(child.into_box());
	}
	#[inline]
	pub fn add_child_widget_box(&mut self, child: Box<dyn VxWidget>) {
		self.children_widgets.push(child);
	}
	#[inline]
	pub fn add_child(&mut self, id: VxWidgetId) {
		if self.children.contains(&id) { return; }
		self.children.push(id);
	}
}

impl VxWidgetContext {
	#[inline]
	pub(crate) const fn set_widget_id(&mut self, id: VxWidgetId) { self.id = Some(id); }
	#[inline]
	pub(crate) fn set_dirty_command_sender(&mut self, sender: VxDirtyCommandSender) { self.dirty_command_sender = Some(sender); }
	#[inline]
	pub(crate) fn set_hbvh_affiliation(&mut self, affiliation: VxHbvhAffiliation<VxWidgetId>) {
		if self.hbvh_affiliation == affiliation { return; }
		self.hbvh_affiliation = affiliation;
	}
}

pub trait VxWidgetAccessor: std::any::Any {
	fn context(&self) -> &VxWidgetContext;
	fn context_mut(&mut self) -> &mut VxWidgetContext;
	fn as_any(&self) -> &dyn std::any::Any;
	fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
	fn into_any(self: Box<Self>) -> Box<dyn std::any::Any>;
}

pub trait VxWidget: VxWidgetAccessor {
	#[inline]
	fn bounding_rect(&self) -> VxRect {
		self.context().layout_rect()
	}
	#[inline]
	fn layout_rect(&self) -> VxRect {
		self.context().layout_rect()
	}
	fn paint(&mut self, painter: &mut VxPainter, palette: &VxColorPalette);
	fn immediate_paint(&mut self, input: &VxInputState, painter: &mut VxPainter) {
		let _ = input;
		let _ = painter;
	}

	#[inline]
	fn size_policy(&self) -> VxLayoutSizePolicy {
		self.context().size_policy()
	}
	fn size_constraints(&mut self, creator: &mut VxBoundingRectCreator) -> VxLayoutSizeConstraints;

	#[inline]
	fn as_box_layout(&self) -> Option<&dyn VxBoxLayout> { None }
	#[inline]
	fn as_box_layout_mut(&mut self) -> Option<&mut dyn VxBoxLayout> { None }
	#[inline]
	fn as_text_input(&self) -> Option<&dyn VxTextInputWidget> { None }
	#[inline]
	fn as_text_input_mut(&mut self) -> Option<&mut dyn VxTextInputWidget> { None }


	fn mouse_press_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}

	fn mouse_release_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}

	fn mouse_enter_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}

	fn mouse_leave_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}

	fn mouse_move_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}

	fn mouse_wheel_event(&mut self, event: &VxMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}

	fn key_press_event(&mut self, event: &VxKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}

	fn key_release_event(&mut self, event: &VxKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn register_texture_event(&mut self, gpu: &VxGpuResource, system: &mut VxTextureSystem) {
		let _ = gpu;
		let _ = system;
	}
}

pub trait VxWidgetContextWrapExt: VxWidget {
	#[inline]
	fn widget_id(&self) -> Option<VxWidgetId> { self.context().widget_id() }
	#[inline]
	fn parent(&self) -> Option<VxWidgetId> { self.context().parent() }
	#[inline]
	fn children(&self) -> &Vec<VxWidgetId> { &self.context().children() }
	#[inline]
	fn is_visible(&self) -> bool { self.context().is_visible() }
	#[inline]
	fn z_value(&self) -> i32 { self.context().z_value() }
	#[inline]
	fn hbvh_hierarchy(&self) -> VxHbvhHierarchy { self.context().hbvh_hierarchy() }
	#[inline]
	fn update_mode(&self) -> VxRenderMode { self.context().update_mode() }
	#[inline]
	fn is_block_dirty(&self) -> bool { self.context().is_block_dirty() }
	#[inline]
	fn is_block_signal(&self) -> bool { self.context().is_block_signal() }
	#[inline]
	fn is_enabled(&self) -> bool { self.context().is_enabled() }
	#[inline]
	fn is_immediate(&self) -> bool { self.context().is_immediate() }
	#[inline]
	fn is_retained(&self) -> bool { self.context().is_retained() }

	#[inline]
	fn set_parent(&mut self, parent: VxWidgetId) { self.context_mut().set_parent(parent); }
	#[inline]
	fn set_visible(&mut self, visible: bool) { self.context_mut().set_visible(visible); }
	#[inline]
	fn set_z_value(&mut self, z: i32) { self.context_mut().set_z_value(z); }
	#[inline]
	fn set_dirty(&self, dirty: VxDirtyFlag) { self.context().set_dirty(dirty); }
	#[inline]
	fn set_block_signal(&mut self, block_signal: bool) { self.context_mut().set_block_signal(block_signal); }
	#[inline]
	fn set_enabled(&mut self, enabled: bool) { self.context_mut().set_enabled(enabled); }
	#[inline]
	fn set_hbvh_hierarchy(&mut self, hierarchy: VxHbvhHierarchy) {
		self.context_mut().set_hbvh_hierarchy(hierarchy);
	}
	#[inline]
	fn set_update_mode(&mut self, update_mode: VxRenderMode) {
		self.context_mut().set_update_mode(update_mode);
	}
	#[inline]
	fn set_block_dirty(&mut self, block: bool) {
		self.context_mut().set_block_dirty(block);
	}
	fn add_child(&mut self, child_id: VxWidgetId) {
		self.context_mut().add_child(child_id);
	}
	#[inline]
	fn remove_child(&mut self, child_id: VxWidgetId) {
		self.context_mut().children.retain(|&id| id != child_id);
	}
}

pub trait VxWidgetGeometryExt: VxWidget {
	#[inline]
	fn local_pos(&self) -> VxVec2 { self.context().local_pos() }
	#[inline]
	fn local_rotation(&self) -> VxAngle { self.context().local_rotation() }
	#[inline]
	fn local_scale(&self) -> VxSize { self.context().local_scale() }
	#[inline]
	fn local_center_pivot(&self) -> VxVec2 { self.context().local_center_pivot() }
	#[inline]
	fn local_transform(&self) -> VxTransform { self.context().local_transform() }

	#[inline]
	fn absolute_pos(&self) -> VxVec2 { self.context().absolute_pos() }
	#[inline]
	fn absolute_rotation(&self) -> VxAngle { self.context().absolute_rotation() }
	#[inline]
	fn absolute_scale(&self) -> VxSize { self.context().absolute_scale() }
	#[inline]
	fn absolute_center_pivot(&self) -> VxVec2 { self.context().absolute_center_pivot() }
	#[inline]
	fn absolute_transform(&self) -> VxTransform { self.context().absolute_transform() }

	#[inline]
	fn set_pos(&mut self, pos: VxVec2) { self.context_mut().set_local_pos(pos); }
	#[inline]
	fn set_rotation(&mut self, angle: VxAngle) { self.context_mut().set_local_rotation(angle); }
	#[inline]
	fn set_scale(&mut self, scale: VxSize) { self.context_mut().set_local_scale(scale); }
	#[inline]
	fn set_center_pivot(&mut self, pivot: VxVec2) { self.context_mut().set_local_center_pivot(pivot); }
	#[inline]
	fn set_transform(&mut self, transform: VxTransform) { self.context_mut().set_local_transform(transform); }
}

pub trait VxIntoVxWidgetBox: VxWidget {
	fn into_box(self) -> Box<dyn VxWidget>
	where Self: Sized {
		Box::new(self)
	}
}

impl<T: VxWidget + ?Sized> VxWidgetContextWrapExt for T {}
impl<T: VxWidget + ?Sized> VxWidgetGeometryExt for T {}
impl<T: VxWidget + ?Sized> VxIntoVxWidgetBox for T {}

pub trait VxTextInputWidget: VxWidget {
	fn ime_editing_event(&mut self, preedit_text: &str);
	fn ime_finalize_event(&mut self, finalize_text: &str);
}

// signals
vx_signal!(pub struct VxHoveredSignal >> VxVec2);
vx_signal!(pub struct VxLeavedSignal >> VxVec2);
vx_signal!(pub struct VxMovedSignal >> VxVec2);
vx_signal!(pub struct VxPressedSignal >> VxVec2);
vx_signal!(pub struct VxReleasedSignal >> VxVec2);

#[macro_export]
macro_rules! vx_widget_signals {
	($vis:vis struct $name:ident { $($field:ident : $sig_name:ident >> $msg:ty),* $(,)? }) => {
		$(
			$crate::vx_signal!($vis struct $sig_name >> $msg);
		)*

		$vis struct $name<Sender: ?Sized> {
			pub pressed: $crate::abstracts::abstract_widgets::VxPressedSignal<Sender>,
			pub released: $crate::abstracts::abstract_widgets::VxReleasedSignal<Sender>,
			pub hovered: $crate::abstracts::abstract_widgets::VxHoveredSignal<Sender>,
			pub leaved: $crate::abstracts::abstract_widgets::VxLeavedSignal<Sender>,
			pub moved: $crate::abstracts::abstract_widgets::VxMovedSignal<Sender>,
			$( pub $field : $sig_name<Sender>, )*
			_marker: std::marker::PhantomData<Sender>,
		}

		impl<Sender: ?Sized> $name<Sender> {
			#[inline]
			pub fn new() -> Self {
				Self {
					pressed: $crate::abstracts::abstract_widgets::VxPressedSignal::new(),
					released: $crate::abstracts::abstract_widgets::VxReleasedSignal::new(),
					hovered: $crate::abstracts::abstract_widgets::VxHoveredSignal::new(),
					leaved: $crate::abstracts::abstract_widgets::VxLeavedSignal::new(),
					moved: $crate::abstracts::abstract_widgets::VxMovedSignal::new(),
					$( $field : $sig_name::new(), )*
					_marker: std::marker::PhantomData,
				}
			}
		}
	};
}

vx_widget_signals!(pub struct VxDefaultWidgetSignals {});