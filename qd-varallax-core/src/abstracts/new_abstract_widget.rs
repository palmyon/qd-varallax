use std::{
	any::Any,
	ops::{
		Deref,
		DerefMut
	},
	rc::Rc
};

use crate::{
	abstracts::abstract_layouts::{
			VxLayoutSizePolicy,
			VxSizePolicy
		}, core::bvh_index::VxHbvhAffiliationNew, painter::painter::VxPainter, types::{
		event::{
			VxEventResult, VxWidgetKeyEvent, VxWidgetMouseEvent, VxWidgetMouseWheelEvent
		}, gen_vector::{
			VxGenIndex,
			VxGenIndexWrapper
		}, geometry::{VxRect, VxSize, VxVec2}, input::VxInputState, render_commands::VxRenderMode, style::VxColorPalette, transform::{VxAngle, VxTransform}
	}
};



#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct VxWidgetIdNew {
	id: VxGenIndex,
}
impl VxWidgetIdNew {
	#[inline]
	pub(crate) fn new(id: VxGenIndex) -> Self {
		Self { id, }
	}
}
impl VxGenIndexWrapper for VxWidgetIdNew {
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
impl Deref for VxWidgetIdNew {
	type Target = VxGenIndex;
	#[inline]
	fn deref(&self) -> &Self::Target {
		&self.id
	}
}
impl DerefMut for VxWidgetIdNew {
	#[inline]
	fn deref_mut(&mut self) -> &mut Self::Target {
		&mut self.id
	}
}


#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxDirtyFlagNew {
	RequestRepaint,
	RequestUpdateLayout,

	LocationChanged,
	RotationChanged,
	ScaleChanged,
	PivotChanged,
	ShearChanged,
	TransformChanged,

	ParentChanged { old: Option<VxWidgetIdNew> },
	ChildWidgetChanged,
	RenderModeChanged { old: VxRenderMode },
	HbvhChanged { old_desire: bool },

	RebuildAll,
}
impl VxDirtyFlagNew {
	pub const fn priority(self) -> u8 {
		match self {
			Self::RequestRepaint                                                 => 0,
			Self::RenderModeChanged { .. }                                       => 1,
			Self::RequestUpdateLayout                                            => 2,
			Self::LocationChanged | Self::RotationChanged | Self::ScaleChanged |
			Self::PivotChanged | Self::ShearChanged                              => 3,
			Self::TransformChanged                                               => 4,
			Self::ParentChanged { .. } | Self::ChildWidgetChanged                => 5,
			Self::HbvhChanged { .. }                                             => 6,
			Self::RebuildAll                                                     => u8::MAX,
		}
	}
	#[inline]
	pub fn merge(&mut self, other: Self) {
		if self.priority() <= other.priority() && *self != other {
			self.upgrade();
		}
	}
	pub fn upgrade(&mut self) {
		*self = match *self {
			Self::RequestRepaint | Self::RenderModeChanged { .. } => Self::RequestUpdateLayout,
			Self::RequestUpdateLayout => Self::TransformChanged,
			Self::LocationChanged | Self::RotationChanged | Self::ScaleChanged |
			Self::PivotChanged | Self::ShearChanged => Self::TransformChanged,
			Self::TransformChanged => Self::RebuildAll,
			Self::ParentChanged { .. } | Self::ChildWidgetChanged => Self::RebuildAll,
			Self::HbvhChanged { .. } => Self::RebuildAll,
			Self::RebuildAll => Self::RebuildAll,
		};
	}
}


#[derive(Clone)]
pub struct VxDirtyCommandSenderNew {
	handler: Rc<dyn Fn(VxWidgetIdNew, VxDirtyFlagNew)>,
}
impl VxDirtyCommandSenderNew {
	#[inline]
	pub fn new(handler: impl Fn(VxWidgetIdNew, VxDirtyFlagNew) + 'static) -> Self {
		Self { handler: Rc::new(handler) }
	}
	#[inline]
	pub fn mark_dirty(&self, id: VxWidgetIdNew, dirty_flag: VxDirtyFlagNew) {
		(self.handler)(id, dirty_flag);
	}
}


#[derive(Clone, Debug)]
pub struct VxWidgetGeometryContextNew {
	local_transform: VxTransform,
	absolute_transform: VxTransform,
	z_value: i32,
	bounding_rect: VxRect,
	layout_rect: VxRect,
}
impl VxWidgetGeometryContextNew {
	pub fn new() -> Self {
		Self {
			local_transform: VxTransform::default(),
			absolute_transform: VxTransform::default(),
			z_value: 0,
			bounding_rect: VxRect::default(),
			layout_rect: VxRect::default(),
		}
	}
	#[inline]
	pub const fn local_transform(&self) -> VxTransform { self.local_transform }
	#[inline]
	pub const fn absolute_transform(&self) -> VxTransform { self.absolute_transform }
	#[inline]
	pub const fn z_value(&self) -> i32 { self.z_value }
	#[inline]
	pub const fn bounding_rect(&self) -> VxRect { self.bounding_rect }
	#[inline]
	pub const fn layout_rect(&self) -> VxRect { self.layout_rect }
	#[inline]
	pub const fn set_local_transform(&mut self, transform: VxTransform) { self.local_transform = transform; }
	#[inline]
	pub const fn set_absolute_transform(&mut self, transform: VxTransform) { self.absolute_transform = transform; }
	#[inline]
	pub const fn set_z_value(&mut self, z: i32) { self.z_value = z; }
	#[inline]
	pub const fn set_bounding_rect(&mut self, rect: VxRect) { self.bounding_rect = rect; }
	#[inline]
	pub const fn set_layout_rect(&mut self, rect: VxRect) { self.layout_rect = rect; }

	#[inline]
	pub fn local_transform_mut(&mut self) -> &mut VxTransform { &mut self.local_transform }
	#[inline]
	pub fn absolute_transform_mut(&mut self) -> &mut VxTransform { &mut self.absolute_transform }
}


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VxWidgetFlagsContextNew {
	visible: bool,
	block_dirty: bool,
	block_signal: bool,
	is_enabled: bool,
	update_mode: VxRenderMode,
}

impl VxWidgetFlagsContextNew {
	pub fn new() -> Self {
		Self {
			visible: true,
			block_dirty: false,
			block_signal: false,
			is_enabled: true,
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
	pub const fn set_update_mode(&mut self, mode: VxRenderMode) { self.update_mode = mode; }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VxWidgetHbvhContext {
	affiliation: VxHbvhAffiliationNew<VxWidgetIdNew>,
	desire_own_bvh: bool,
}
impl VxWidgetHbvhContext {
	#[inline]
	pub fn new() -> Self {
		Self {
			affiliation: VxHbvhAffiliationNew::Flat,
			desire_own_bvh: false,
		}
	}
	#[inline]
	pub const fn affiliation(&self) -> VxHbvhAffiliationNew<VxWidgetIdNew> { self.affiliation }
	#[inline]
	pub const fn desire_own_bvh(&self) -> bool { self.desire_own_bvh }
	#[inline]
	pub const fn set_affiliation(&mut self, affiliation: VxHbvhAffiliationNew<VxWidgetIdNew>) { self.affiliation = affiliation; }
	#[inline]
	pub const fn set_desire_own_bvh(&mut self, desire: bool) { self.desire_own_bvh = desire; }
}


pub struct VxWidgetContextNew {
	id: Option<VxWidgetIdNew>,
	parent: Option<VxWidgetIdNew>,
	children: Vec<VxWidgetIdNew>,
	children_widgets: Vec<Box<dyn VxWidgetNew>>,
	geometry: VxWidgetGeometryContextNew,
	flags: VxWidgetFlagsContextNew,
	hbvh: VxWidgetHbvhContext,
	dirty_command_sender: Option<VxDirtyCommandSenderNew>,

	size_policy: VxLayoutSizePolicy,
}

impl VxWidgetContextNew {
	pub fn new() -> Self {
		Self {
			id: None,
			parent: None,
			children: Vec::new(),
			children_widgets: Vec::new(),
			geometry: VxWidgetGeometryContextNew::new(),
			flags: VxWidgetFlagsContextNew::new(),
			hbvh: VxWidgetHbvhContext::new(),
			dirty_command_sender: None,
			size_policy: VxLayoutSizePolicy::new(VxSizePolicy::Preferred, VxSizePolicy::Preferred),
		}
	}

	#[inline]
	pub const fn widget_id(&self) -> Option<VxWidgetIdNew> { self.id }
	#[inline]
	pub const fn parent(&self) -> Option<VxWidgetIdNew> { self.parent }
	#[inline]
	pub const fn children(&self) -> &Vec<VxWidgetIdNew> { &self.children }
	#[inline]
	pub const fn children_widgets(&self) -> &Vec<Box<dyn VxWidgetNew>> { &self.children_widgets }
	#[inline]
	pub const fn hbvh_affiliation(&self) -> VxHbvhAffiliationNew<VxWidgetIdNew> { self.hbvh.affiliation() }
	#[inline]
	pub const fn geometry_context(&self) -> &VxWidgetGeometryContextNew { &self.geometry }
	#[inline]
	pub const fn flags_context(&self) -> VxWidgetFlagsContextNew { self.flags }
	#[inline]
	pub const fn hbvh_context(&self) -> &VxWidgetHbvhContext { &self.hbvh }
	#[inline]
	pub const fn size_policy(&self) -> VxLayoutSizePolicy { self.size_policy }

	pub fn set_size_policy(&mut self, policy: VxLayoutSizePolicy) {
		if self.size_policy == policy { return; }
		self.size_policy = policy;
	}
	pub fn set_horizontal_size_policy(&mut self, policy: VxSizePolicy) {
		if self.size_policy.horizontal_policy() == policy { return; }
		self.size_policy.set_horizontal_size_policy(policy);
	}
	pub fn set_vertical_size_policy(&mut self, policy: VxSizePolicy) {
		if self.size_policy.vertical_policy() == policy { return; }
		self.size_policy.set_vertical_size_policy(policy);
	}
}

impl VxWidgetContextNew {
	pub(crate) fn set_widget_id(&mut self, id: VxWidgetIdNew) {
		self.id = Some(id);
	}
	pub(crate) fn set_dirty_command_sender(&mut self, sender: VxDirtyCommandSenderNew) {
		self.dirty_command_sender = Some(sender);
	}
	pub(crate) fn take_children_widgets(&mut self) -> Vec<Box<dyn VxWidgetNew>> {
		std::mem::take(&mut self.children_widgets)
	}
	pub(crate) fn set_dirty(&self, flag: VxDirtyFlagNew) {
		if let (Some(id), Some(sender)) = (self.id, &self.dirty_command_sender) {
			sender.mark_dirty(id, flag);
		}
	}
}

impl VxWidgetContextNew {
	pub fn set_parent(&mut self, parent: Option<VxWidgetIdNew>) {
		if self.parent == parent { return; }
		let old = self.parent;
		self.parent = parent;
		self.set_dirty(VxDirtyFlagNew::ParentChanged { old });
	}
	#[inline]
	pub fn add_child(&mut self, child: VxWidgetIdNew) {
		if self.children().contains(&child) { return; }
		self.children.push(child);
		self.set_dirty(VxDirtyFlagNew::ChildWidgetChanged);
	}
	#[inline]
	pub fn remove_child(&mut self, child: VxWidgetIdNew) {
		self.children.retain(|&id| id != child);
		self.set_dirty(VxDirtyFlagNew::ChildWidgetChanged);
	}
	#[inline]
	pub fn add_child_widget<W: VxWidgetNew>(&mut self, child: W) {
		self.children_widgets.push(Box::new(child));
		self.set_dirty(VxDirtyFlagNew::ChildWidgetChanged);
	}

	#[inline]
	pub fn set_pos(&mut self, pos: VxVec2) {
		if self.geometry.local_transform().pos() == pos { return; }
		self.geometry.local_transform_mut().set_pos(pos);
		self.set_dirty(VxDirtyFlagNew::LocationChanged);
	}
	#[inline]
	pub fn set_rotation(&mut self, rotation: VxAngle) {
		if self.geometry.local_transform().rotation() == rotation { return; }
		self.geometry.local_transform_mut().set_rotation(rotation);
		self.set_dirty(VxDirtyFlagNew::RotationChanged);
	}
	#[inline]
	pub fn set_scale(&mut self, scale: VxSize) {
		if self.geometry.local_transform().scale() == scale { return; }
		self.geometry.local_transform_mut().set_scale(scale);
		self.set_dirty(VxDirtyFlagNew::ScaleChanged);
	}
	#[inline]
	pub fn set_pivot(&mut self, pivot: VxVec2) {
		if self.geometry.local_transform().pivot() == pivot { return; }
		self.geometry.local_transform_mut().set_pivot(pivot);
		self.set_dirty(VxDirtyFlagNew::PivotChanged);
	}
	#[inline]
	pub fn set_shear(&mut self, shear: VxVec2) {
		if self.geometry.local_transform().shear() == shear { return; }
		self.geometry.local_transform_mut().set_shear(shear);
		self.set_dirty(VxDirtyFlagNew::ShearChanged);
	}

	#[inline]
	pub fn set_bounding_rect(&mut self, rect: VxRect) {
		if self.geometry.bounding_rect() == rect { return; }
		self.geometry.set_bounding_rect(rect);
	}

	#[inline]
	pub fn set_z_value(&mut self, z: i32) {
		if self.geometry.z_value() == z { return; }
		self.geometry.set_z_value(z);
		self.set_dirty(VxDirtyFlagNew::RequestRepaint);
	}
	#[inline]
	pub fn set_visible(&mut self, visible: bool) {
		if self.flags.is_visible() == visible { return; }
		self.flags.set_visible(visible);
		self.set_dirty(VxDirtyFlagNew::RequestRepaint);
	}
	#[inline]
	pub fn set_enabled(&mut self, enabled: bool) {
		if self.flags.is_enabled() == enabled { return; }
		self.flags.set_enabled(enabled);
		self.set_dirty(VxDirtyFlagNew::RequestRepaint);
	}
	#[inline]
	pub fn set_block_dirty(&mut self, block: bool) {
		self.flags.set_block_dirty(block);
	}
	#[inline]
	pub fn set_block_signal(&mut self, block: bool) {
		self.flags.set_block_signal(block);
	}
	#[inline]
	pub fn set_update_mode(&mut self, mode: VxRenderMode) {
		if self.flags.update_mode() == mode { return; }
		let old = self.flags.update_mode();
		self.flags.set_update_mode(mode);
		self.set_dirty(VxDirtyFlagNew::RenderModeChanged { old });
	}

	#[inline]
	pub fn set_desire_own_bvh(&mut self, desire: bool) {
		if self.hbvh.desire_own_bvh() == desire { return; }
		let old_desire = self.hbvh.desire_own_bvh();
		self.hbvh.set_desire_own_bvh(desire);
		self.set_dirty(VxDirtyFlagNew::HbvhChanged { old_desire });
	}
}

pub trait VxWidgetContextAccessor: Any {
	fn context(&self) -> &VxWidgetContextNew;
	fn context_mut(&mut self) -> &mut VxWidgetContextNew;
	fn as_any(&self) -> &dyn Any;
	fn as_any_mut(&mut self) -> &mut dyn Any;
	fn into_any(self: Box<Self>) -> Box<dyn Any>;
}


pub trait VxWidgetNew: VxWidgetContextAccessor {
	fn paint(&mut self, painter: &mut VxPainter, palette: &VxColorPalette);
	fn immediate_paint(&mut self, input: &VxInputState, painter: &mut VxPainter);
	fn bounding_rect(&self) -> VxRect {
		self.context().geometry_context().bounding_rect()
	}
	fn layout_rect(&self) -> VxRect {
		self.context().geometry_context().layout_rect()
	}
	fn hit_test(&self, local_pos: VxVec2) -> bool {
		self.bounding_rect().contains(local_pos)
	}

	fn mouse_press_event(&mut self, event: VxWidgetMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn mouse_release_event(&mut self, event: VxWidgetMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn mouse_enter_event(&mut self, event: VxWidgetMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn mouse_leave_event(&mut self, event: VxWidgetMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn mouse_move_event(&mut self, event: VxWidgetMouseEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn mouse_wheel_event(&mut self, event: VxWidgetMouseWheelEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn key_press_event(&mut self, event: VxWidgetKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
	fn key_release_event(&mut self, event: VxWidgetKeyEvent) -> VxEventResult {
		let _ = event;
		VxEventResult::Ignore
	}
}


pub trait VxWidgetContextWrapExtNew: VxWidgetNew {
	#[inline]
	fn widget_id(&self) -> Option<VxWidgetIdNew> { self.context().widget_id() }
	#[inline]
	fn parent(&self) -> Option<VxWidgetIdNew> { self.context().parent() }
	#[inline]
	fn children(&self) -> &Vec<VxWidgetIdNew> { self.context().children() }
	#[inline]
	fn children_widgets(&self) -> &Vec<Box<dyn VxWidgetNew>> { self.context().children_widgets() }
	#[inline]
	fn geometry_context(&self) -> &VxWidgetGeometryContextNew { self.context().geometry_context() }
	#[inline]
	fn flags_context(&self) -> VxWidgetFlagsContextNew { self.context().flags_context() }
	#[inline]
	fn hbvh_context(&self) -> &VxWidgetHbvhContext { self.context().hbvh_context() }
	#[inline]
	fn size_policy(&self) -> VxLayoutSizePolicy { self.context().size_policy() }

	#[inline]
	fn set_parent(&mut self, parent: Option<VxWidgetIdNew>) { self.context_mut().set_parent(parent); }
	#[inline]
	fn add_child(&mut self, child: VxWidgetIdNew) { self.context_mut().add_child(child); }
	#[inline]
	fn remove_child(&mut self, child: VxWidgetIdNew) { self.context_mut().remove_child(child); }
	#[inline]
	fn add_child_widget<W: VxWidgetNew>(&mut self, child: W) { self.context_mut().add_child_widget(child); }

	#[inline]
	fn local_transform(&self) -> VxTransform { self.geometry_context().local_transform() }
	#[inline]
	fn absolute_transform(&self) -> VxTransform { self.geometry_context().absolute_transform() }
	#[inline]
	fn local_pos(&self) -> VxVec2 { self.local_transform().pos() }
	#[inline]
	fn local_rotation(&self) -> VxAngle { self.local_transform().rotation() }
	#[inline]
	fn local_scale(&self) -> VxSize { self.local_transform().scale() }
	#[inline]
	fn local_shear(&self) -> VxVec2 { self.local_transform().shear() }
	#[inline]
	fn local_pivot(&self) -> VxVec2 { self.local_transform().pivot() }
	#[inline]
	fn absolute_pos(&self) -> VxVec2 { self.absolute_transform().pos() }
	#[inline]
	fn absolute_rotation(&self) -> VxAngle { self.absolute_transform().rotation() }
	#[inline]
	fn absolute_scale(&self) -> VxSize { self.absolute_transform().scale() }
	#[inline]
	fn absolute_shear(&self) -> VxVec2 { self.absolute_transform().shear() }
	#[inline]
	fn absolute_pivot(&self) -> VxVec2 { self.absolute_transform().pivot() }

	#[inline]
	fn set_pos(&mut self, pos: VxVec2) { self.context_mut().set_pos(pos); }
	#[inline]
	fn set_rotation(&mut self, rotation: VxAngle) { self.context_mut().set_rotation(rotation); }
	#[inline]
	fn set_scale(&mut self, scale: VxSize) { self.context_mut().set_scale(scale); }
	#[inline]
	fn set_pivot(&mut self, pivot: VxVec2) { self.context_mut().set_pivot(pivot); }
	#[inline]
	fn set_shear(&mut self, shear: VxVec2) { self.context_mut().set_shear(shear); }

	#[inline]
	fn z_value(&self) -> i32 { self.geometry_context().z_value() }
	#[inline]
	fn is_visible(&self) -> bool { self.flags_context().is_visible() }
	#[inline]
	fn is_enabled(&self) -> bool { self.flags_context().is_enabled() }
	#[inline]
	fn is_block_dirty(&self) -> bool { self.flags_context().is_block_dirty() }
	#[inline]
	fn is_block_signal(&self) -> bool { self.flags_context().is_block_signal() }
	#[inline]
	fn update_mode(&self) -> VxRenderMode { self.flags_context().update_mode() }
	#[inline]
	fn is_immediate(&self) -> bool { self.update_mode() == VxRenderMode::Immediate }
	#[inline]
	fn is_retained(&self) -> bool { self.update_mode() == VxRenderMode::Retained }
	#[inline]
	fn has_children(&self) -> bool { !self.children().is_empty() }

	#[inline]
	fn set_z_value(&mut self, z: i32) { self.context_mut().set_z_value(z); }
	#[inline]
	fn set_visible(&mut self, visible: bool) { self.context_mut().set_visible(visible); }
	#[inline]
	fn set_enabled(&mut self, enabled: bool) { self.context_mut().set_enabled(enabled); }
	#[inline]
	fn set_block_dirty(&mut self, block: bool) { self.context_mut().set_block_dirty(block); }
	#[inline]
	fn set_block_signal(&mut self, block: bool) { self.context_mut().set_block_signal(block); }
	#[inline]
	fn set_update_mode(&mut self, mode: VxRenderMode) { self.context_mut().set_update_mode(mode); }

	#[inline]
	fn bvh_affiliation(&self) -> VxHbvhAffiliationNew<VxWidgetIdNew> { self.hbvh_context().affiliation() }
	#[inline]
	fn is_desire_own_bvh(&self) -> bool { self.hbvh_context().desire_own_bvh() }

	#[inline]
	fn set_desire_own_bvh(&mut self, desire: bool) { self.context_mut().set_desire_own_bvh(desire); }

	#[inline]
	fn horizontal_size_policy(&self) -> VxSizePolicy { self.size_policy().horizontal_policy() }
	#[inline]
	fn vertical_size_policy(&self) -> VxSizePolicy { self.size_policy().vertical_policy() }

	#[inline]
	fn set_dirty(&mut self, flag: VxDirtyFlagNew) { self.context_mut().set_dirty(flag); }
}


impl<T: VxWidgetNew + ?Sized> VxWidgetContextWrapExtNew for T {}