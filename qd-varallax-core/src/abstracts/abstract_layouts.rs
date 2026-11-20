use ahash::{AHashMap, AHashSet};

use crate::{
	abstracts::abstract_widgets::{
		VxDirtyFlag, VxWidget, VxWidgetContextWrapExt, VxWidgetId
	}, core::{
		glyph::VxFont,
		resource::VxAppResource
	}, types::{
		gen_vector::VxGenVector,
		geometry::{
			VxRect,
			VxSize,
			VxVec2
		}
	}
};


pub struct VxBoundingRectCreator<'a> {
	res: &'a mut VxAppResource,
}
impl<'a> VxBoundingRectCreator<'a> {
	pub(crate) fn new(res: &'a mut VxAppResource) -> Self {
		Self { res }
	}
	#[inline]
	pub fn create_text_bounding_rect(&mut self, text: &str, font: VxFont) -> VxRect {
		self.res.fonts.create_text_bounding_rect(&self.res.gpu, font, text)
	}
}

#[derive(Clone, Copy)]
pub struct VxImmediateLayoutContext {
	cursor: VxVec2,
	available_size: VxSize,
}
impl VxImmediateLayoutContext {
	#[inline]
	pub const fn new(available_size: VxSize) -> Self {
		Self {
			cursor: VxVec2::new(0.0, 0.0),
			available_size,
		}
	}
	#[inline]
	pub const fn cursor(&self) -> VxVec2 {
		self.cursor
	}
	#[inline]
	pub const fn set_cursor(&mut self, cursor: VxVec2) {
		self.cursor = cursor;
	}
}

// Spatial Anchor Layout System ========================================
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum VxSpatialLayoutAnchor {
	#[default]
	Window,
	ParentWidget,
	Widget(VxWidgetId),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VxSpatialLayoutAxisRule {
	Fixed { offset: f32, size: f32 },
	Content { offset: f32 },
	Ratio { offset: f32, ratio: f32 },
	Align {
		target_edge: VxSpatialLayoutEdge,
		my_edge: VxSpatialLayoutEdge,
		offset: f32,
		size: VxSpatialLayoutSizeRule,
	},
	Fill { margin_start: f32, margin_end: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum VxSpatialLayoutEdge {
	/// AxisX => Left, AxisY => Top
	Start,
	#[default]
	Center,
	/// AxisX => Right, AxisY => Bottom
	End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VxSpatialLayoutSizeRule {
	Fixed(f32),
	Content,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VxSpatialLayout {
	anchor_x: VxSpatialLayoutAnchor,
	rule_x: VxSpatialLayoutAxisRule,
	anchor_y: VxSpatialLayoutAnchor,
	rule_y: VxSpatialLayoutAxisRule,
}

impl Default for VxSpatialLayout {
	#[inline]
	fn default() -> Self {
		Self {
			anchor_x: VxSpatialLayoutAnchor::ParentWidget,
			rule_x: VxSpatialLayoutAxisRule::Fixed { offset: 0.0, size: 100.0 },
			anchor_y: VxSpatialLayoutAnchor::ParentWidget,
			rule_y: VxSpatialLayoutAxisRule::Fixed { offset: 0.0, size: 100.0 },
		}
	}
}

impl VxSpatialLayout {
	pub const fn new() -> Self {
		Self {
			anchor_x: VxSpatialLayoutAnchor::ParentWidget,
			rule_x: VxSpatialLayoutAxisRule::Align {
				target_edge: VxSpatialLayoutEdge::Center,
				my_edge: VxSpatialLayoutEdge::Center,
				offset: 0.0,
				size: VxSpatialLayoutSizeRule::Content,
			},
			anchor_y: VxSpatialLayoutAnchor::ParentWidget,
			rule_y: VxSpatialLayoutAxisRule::Align {
				target_edge: VxSpatialLayoutEdge::Center,
				my_edge: VxSpatialLayoutEdge::Center,
				offset: 0.0,
				size: VxSpatialLayoutSizeRule::Content,
			},
		}
	}
	// (pos(min), size) for 1D
	pub fn compute_axis_1d(
		rule: VxSpatialLayoutAxisRule,
		target_min: f32,
		target_size: f32,
		intrinsic_size: Option<f32>,
	) -> (f32, f32) {
		match rule {
			VxSpatialLayoutAxisRule::Fixed { offset, size } => {
				(target_min + offset, size.max(0.0))
			}
			VxSpatialLayoutAxisRule::Content { offset } => {
				let size = intrinsic_size.unwrap_or(0.0).max(0.0);
				(target_min + offset, size)
			}
			VxSpatialLayoutAxisRule::Ratio { offset, ratio } => {
				let size = (target_size * ratio).max(0.0);
				(target_min + offset, size)
			}
			VxSpatialLayoutAxisRule::Align { target_edge, my_edge, offset, size } => {
				let my_size = match size {
					VxSpatialLayoutSizeRule::Fixed(s) => s,
					VxSpatialLayoutSizeRule::Content => intrinsic_size.unwrap_or(0.0)
				}.max(0.0);
				let target_pos = match target_edge {
					VxSpatialLayoutEdge::Start => target_min,
					VxSpatialLayoutEdge::Center => target_min + target_size * 0.5,
					VxSpatialLayoutEdge::End => target_min + target_size,
				};
				let my_min = match my_edge {
					VxSpatialLayoutEdge::Start => target_pos + offset,
					VxSpatialLayoutEdge::Center => target_pos - (my_size * 0.5) + offset,
					VxSpatialLayoutEdge::End => target_pos - my_size + offset,
			};
				(my_min, my_size)
			}
			VxSpatialLayoutAxisRule::Fill { margin_start, margin_end } => {
				let my_min = target_min + margin_start;
				let my_size = (target_size - margin_start - margin_end).max(0.0);
				(my_min, my_size)
			}
		}
	}

	#[inline]
	pub fn with_anchor_x(mut self, anchor_x: VxSpatialLayoutAnchor) -> Self {
		self.anchor_x = anchor_x;
		self
	}
	#[inline]
	pub fn with_anchor_y(mut self, anchor_y: VxSpatialLayoutAnchor) -> Self {
		self.anchor_y = anchor_y;
		self
	}
	#[inline]
	pub fn with_rule_x(mut self, rule_x: VxSpatialLayoutAxisRule) -> Self {
		self.rule_x = rule_x;
		self
	}
	#[inline]
	pub fn with_rule_y(mut self, rule_y: VxSpatialLayoutAxisRule) -> Self {
		self.rule_y = rule_y;
		self
	}
}

struct VxSpatialLayoutVisitingGuard<'a> {
	resolver: &'a mut VxSpatialLayoutResolver,
	target_id: VxWidgetId,
}
impl<'a> Drop for VxSpatialLayoutVisitingGuard<'a> {
	#[inline]
	fn drop(&mut self) {
		self.resolver.visiting.remove(&self.target_id);
	}
}
impl<'a> VxSpatialLayoutVisitingGuard<'a> {
	#[inline]
	pub const fn new(resolver: &'a mut VxSpatialLayoutResolver, target_id: VxWidgetId) -> Self {
		Self {
			resolver, target_id
		}
	}
}

pub struct VxSpatialLayoutResolver {
	computed_rects: AHashMap<VxWidgetId, VxRect>,
	last_computed_rects: Vec<(VxWidgetId, VxRect)>,
	visiting: AHashSet<VxWidgetId>,
}

impl VxSpatialLayoutResolver {
	#[inline]
	pub fn new() -> Self {
		Self { computed_rects: AHashMap::new(), last_computed_rects: Vec::new(), visiting: AHashSet::new() }
	}

	// pub fn resolve_at(
	// 	&mut self,
	// 	bounding_rect_creator: &mut VxBoundingRectCreator,
	// 	target_widget_id: VxWidgetId,
	// 	all_widgets: &mut VxGenVector<Box<dyn VxWidget>>,
	// 	window_size: VxSize,
	// ) -> Option<VxRect> {
	// 	if let Some(&rect) = self.computed_rects.get(&target_widget_id) {
	// 		return Some(rect);
	// 	}

	// 	if self.visiting.contains(&target_widget_id) {
	// 		eprintln!("VxSpatialLayoutResolver> CircularError: Circular layout dependency detacted on Widget: {:?}", target_widget_id);
	// 		return None;
	// 	}

	// 	let size_hint: Option<VxSize> = None;
	// 	{
	// 		let widget = all_widgets.get_mut(target_widget_id.id())?;
	// 		size_hint = widget.size_hint(bounding_rect_creator);
	// 	}
		
	// 	let widget = all_widgets.get(target_widget_id.id())?;
	// 	self.visiting.insert(target_widget_id);
	// 	let guard = VxSpatialLayoutVisitingGuard::new(self, target_widget_id);

	// 	let layout = widget.layout();
	// 	let anchor_x = layout.anchor_x;
	// 	let anchor_y = layout.anchor_y;
	// 	let rule_x = layout.rule_x;
	// 	let rule_y = layout.rule_y;
	// 	let parent = widget.parent();

	// 	let (x_min, x_size) = guard.resolver.get_anchor_bounds_1d(
	// 		bounding_rect_creator,
	// 		anchor_x,
	// 		parent,
	// 		true,
	// 		all_widgets,
	// 		window_size
	// 	);
	// 	let (x, width) = VxSpatialLayout::compute_axis_1d(
	// 		rule_x,
	// 		x_min,
	// 		x_size,
	// 		size_hint.map(|s| s.width())
	// 	);

	// 	let (y_min, y_size) = guard.resolver.get_anchor_bounds_1d(
	// 		bounding_rect_creator,
	// 		anchor_y,
	// 		parent,
	// 		false,
	// 		all_widgets,
	// 		window_size
	// 	);
	// 	let (y, height) = VxSpatialLayout::compute_axis_1d(
	// 		rule_y,
	// 		y_min,
	// 		y_size,
	// 		size_hint.map(|s| s.height())
	// 	);

	// 	let final_rect = VxRect::new(x, y, width, height);
	// 	guard.resolver.computed_rects.insert(target_widget_id, final_rect);
	// 	guard.resolver.last_computed_rects.push((target_widget_id, final_rect));

	// 	Some(final_rect)
	// }

	// fn get_anchor_bounds_1d(
	// 	&mut self,
	// 	bounding_rect_creator: &mut VxBoundingRectCreator,
	// 	anchor: VxSpatialLayoutAnchor,
	// 	parent_id: Option<VxWidgetId>,
	// 	is_x: bool,
	// 	widgets: &mut VxGenVector<Box<dyn VxWidget>>,
	// 	window_size: VxSize,
	// ) -> (f32, f32) {
	// 	match anchor {
	// 		VxSpatialLayoutAnchor::Window => {
	// 			if is_x {
	// 				(0.0, window_size.width())
	// 			} else {
	// 				(0.0, window_size.height())
	// 			}
	// 		}
	// 		VxSpatialLayoutAnchor::ParentWidget => {
	// 			if let Some(parent) = parent_id {
	// 				if let Some(parent_rect) = self.resolve_at(bounding_rect_creator, parent, widgets, window_size) {
	// 					return if is_x {
	// 						(parent_rect.x(), parent_rect.width())
	// 					} else {
	// 						(parent_rect.y(), parent_rect.height())
	// 					}
	// 				}
	// 			}
	// 			self.get_anchor_bounds_1d(bounding_rect_creator, VxSpatialLayoutAnchor::Window, None, is_x, widgets, window_size)
	// 		}
	// 		VxSpatialLayoutAnchor::Widget(target_id) => {
	// 			if let Some(target_rect) = self.resolve_at(bounding_rect_creator, target_id, widgets, window_size) {
	// 				if is_x {
	// 					(target_rect.x(), target_rect.width())
	// 				} else {
	// 					(target_rect.y(), target_rect.height())
	// 				}
	// 			} else {
	// 				self.get_anchor_bounds_1d(bounding_rect_creator, VxSpatialLayoutAnchor::ParentWidget, parent_id, is_x, widgets, window_size)
	// 			}
	// 		}
	// 	}
	// }

	#[inline]
	pub fn clear(&mut self) {
		self.computed_rects.clear();
		self.visiting.clear();
	}

	#[inline]
	pub fn invalidate(&mut self, target_id: VxWidgetId) {
		self.computed_rects.remove(&target_id);
	}
}

// =================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VxSizePolicy {
	Fixed,
	Preferred,
	Expanding,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VxLayoutSizePolicy {
	horizontal: VxSizePolicy,
	vertical: VxSizePolicy,
}

impl VxLayoutSizePolicy {
	#[inline]
	pub const fn new(horizontal: VxSizePolicy, vertical: VxSizePolicy) -> Self {
		Self { horizontal, vertical }
	}
	#[inline]
	pub fn horizontal_policy(&self) -> VxSizePolicy { self.horizontal }
	#[inline]
	pub fn vertical_policy(&self) -> VxSizePolicy { self.vertical }
	#[inline]
	pub fn set_horizontal_size_policy(&mut self, policy: VxSizePolicy) { self.horizontal = policy; }
	#[inline]
	pub fn set_vertical_size_policy(&mut self, policy: VxSizePolicy) { self.vertical = policy; }
}

#[derive(Clone, Copy, Debug)]
pub struct VxLayoutSizeConstraints {
	min_size: VxSize,
	preferred_size: VxSize,
	max_size: VxSize,
}

impl VxLayoutSizeConstraints {
	pub fn new(
		min_size: VxSize,
		preferred_size: VxSize,
		max_size: VxSize,
	) -> Self {
		Self { min_size, preferred_size, max_size }
	}

	#[inline]
	pub const fn min_size(&self) -> VxSize { self.min_size }
	#[inline]
	pub const fn preferred_size(&self) -> VxSize { self.preferred_size }
	#[inline]
	pub const fn max_size(&self) -> VxSize { self.max_size }
	#[inline]
	pub const fn set_min_size(&mut self, size: VxSize) { self.min_size = size; }
	#[inline]
	pub const fn set_preferred_size(&mut self, size: VxSize) { self.preferred_size = size; }
	#[inline]
	pub const fn set_max_size(&mut self, size: VxSize) { self.max_size = size; }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum VxOrientation {
	#[default]
	Horizontal,
	Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum VxAlignment {
	Start,
	Center,
	End,
	#[default]
	Stretch,
}

#[derive(Default, Clone, Copy)]
pub struct VxBoxLayoutContext {
	orientation: VxOrientation,
	main_alignment: VxAlignment,
	cross_alignment: VxAlignment,
	spacing: f32,
	padding: f32,
}

impl VxBoxLayoutContext {
	#[inline]
	pub fn new() -> Self {
		Self {
			orientation: VxOrientation::Vertical,
			main_alignment: VxAlignment::Center,
			cross_alignment: VxAlignment::Center,
			spacing: 10.0,
			padding: 5.0,
		}
	}
}

// getter and setter
impl VxBoxLayoutContext {
	#[inline]
	pub const fn orientation(&self) -> VxOrientation { self.orientation }
	#[inline]
	pub const fn main_alignment(&self) -> VxAlignment { self.main_alignment }
	#[inline]
	pub const fn cross_alignment(&self) -> VxAlignment { self.cross_alignment }
	#[inline]
	pub const fn spacing(&self) -> f32 { self.spacing }
	#[inline]
	pub const fn padding(&self) -> f32 { self.padding }

	#[inline]
	pub const fn set_orientation(&mut self, orientation: VxOrientation) {
		self.orientation = orientation;
	}
	#[inline]
	pub const fn set_main_alignment(&mut self, main_alignment: VxAlignment) {
		self.main_alignment = main_alignment;
	}
	#[inline]
	pub const fn set_cross_alignment(&mut self, cross_alignment: VxAlignment) {
		self.cross_alignment = cross_alignment;
	}
	#[inline]
	pub const fn set_spacing(&mut self, spacing: f32) {
		self.spacing = spacing;
	}
	#[inline]
	pub const fn set_padding(&mut self, padding: f32) {
		self.padding = padding;
	}
}

pub trait VxBoxLayoutAccessor: std::any::Any {
	fn layout_context(&self) -> &VxBoxLayoutContext;
	fn layout_context_mut(&mut self) -> &mut VxBoxLayoutContext;
	fn as_any_layout(&self) -> &dyn std::any::Any;
	fn as_any_layout_mut(&mut self) -> &mut dyn std::any::Any;
}

pub trait VxBoxLayout: VxWidget + VxBoxLayoutAccessor {
	fn layout_fn(&self) -> (
		fn(
			&VxBoxLayoutContext,
			&mut VxBoundingRectCreator<'_>,
			VxRect, &[VxWidgetId],
			&mut VxGenVector<Box<dyn VxWidget>>,
			&mut Vec<VxLayoutChildMeta>,
			&mut Vec<(VxWidgetId, VxRect)>,
		),
		VxBoxLayoutContext
	);
}

pub trait VxBoxLayoutCalcrator: VxBoxLayout {
	fn calc_layout(
		ctx: &VxBoxLayoutContext,
		bounding_rect_creator: &mut VxBoundingRectCreator,
		own_rect: VxRect,
		children: &[VxWidgetId],
		widgets: &mut VxGenVector<Box<dyn VxWidget>>,
		child_meta_workspace: &mut Vec<VxLayoutChildMeta>,
		results: &mut Vec<(VxWidgetId, VxRect)>,
	);

	// fn calc_box_layout_contains_size(
	// 	widgets: &mut VxGenVector<Box<dyn VxWidget>>,
	// 	layout_context: VxBoxLayoutContext,
	// 	children: &[VxWidgetId],
	// ) -> VxSize {
	// 	let mut result = VxSize::default();
	// 	for child in children {
	// 		if let Some(widget) = widgets.get_mut(child) {
	// 			result += widget
	// 		}
	// 	}
	// 	result
	// }
}

pub trait VxBoxLayoutContextWrapExt: VxBoxLayout {
	#[inline]
	fn orientation(&self) -> VxOrientation { self.layout_context().orientation() }
	#[inline]
	fn main_alignment(&self) -> VxAlignment { self.layout_context().main_alignment() }
	#[inline]
	fn cross_alignment(&self) -> VxAlignment { self.layout_context().cross_alignment() }
	#[inline]
	fn spacing(&self) -> f32 { self.layout_context().spacing() }
	#[inline]
	fn padding(&self) -> f32 { self.layout_context().padding() }

	#[inline]
	fn set_orientation(&mut self, orientation: VxOrientation) {
		self.layout_context_mut().set_orientation(orientation);
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
	#[inline]
	fn set_main_alignment(&mut self, main_alignment: VxAlignment) {
		self.layout_context_mut().set_main_alignment(main_alignment);
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
	#[inline]
	fn set_cross_alignment(&mut self, cross_alignment: VxAlignment) {
		self.layout_context_mut().set_cross_alignment(cross_alignment);
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
	#[inline]
	fn set_spacing(&mut self, spacing: f32) {
		self.layout_context_mut().set_spacing(spacing);
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
	#[inline]
	fn set_padding(&mut self, padding: f32) {
		self.layout_context_mut().set_padding(padding);
		self.set_dirty(VxDirtyFlag::RequestUpdateLayout);
	}
}

pub trait VxBoxLayoutFunctionExt: VxBoxLayout {
	#[inline]
	fn add_widget<W: VxWidget>(&mut self, widget: W) {
		self.context_mut().add_child_widget(widget);
	}
	#[inline]
	fn add_widgets(&mut self, widgets: impl IntoIterator<Item = Box<dyn VxWidget>>) {
		for widget in widgets.into_iter() {
			self.context_mut().add_child_widget_box(widget);
		}
	}
}

impl<T: VxBoxLayout + ?Sized> VxBoxLayoutContextWrapExt for T {}
impl<T: VxBoxLayout + ?Sized> VxBoxLayoutFunctionExt for T {}


#[derive(Clone, Copy, Debug)]
pub struct VxLayoutChildMeta {
    id: VxWidgetId,
    policy: VxLayoutSizePolicy,
    constraints: VxLayoutSizeConstraints,
    computed_size: VxSize,
}

impl VxLayoutChildMeta {
    pub fn new(id: VxWidgetId, policy: VxLayoutSizePolicy, constraints: VxLayoutSizeConstraints, computed_size: VxSize) -> Self {
        Self { id, policy, constraints, computed_size }
    }

    #[inline]
    pub const fn id(&self) -> VxWidgetId { self.id }
    #[inline]
    pub const fn policy(&self) -> VxLayoutSizePolicy { self.policy }
    #[inline]
    pub const fn constraints(&self) -> VxLayoutSizeConstraints { self.constraints }
    #[inline]
    pub const fn computed_size(&self) -> VxSize { self.computed_size }

	#[inline]
    pub const fn set_id(&mut self, id: VxWidgetId) { self.id = id; }
	#[inline]
    pub const fn set_policy(&mut self, policy: VxLayoutSizePolicy) { self.policy = policy; }
	#[inline]
    pub const fn set_constraints(&mut self, constraints: VxLayoutSizeConstraints) { self.constraints = constraints; }
	#[inline]
    pub const fn set_computed_size(&mut self, computed_size: VxSize) { self.computed_size = computed_size; }
}


pub(crate) struct VxLayoutResolver {
	computed_rects: AHashMap<VxWidgetId, VxRect>,
	need_update_layout_id: AHashSet<VxWidgetId>,
	workspace: Vec<VxLayoutChildMeta>,
	results: Vec<(VxWidgetId, VxRect)>,
}

impl VxLayoutResolver {
	#[inline]
	pub(crate) fn new() -> Self {
		Self {
			computed_rects: AHashMap::new(),
			need_update_layout_id: AHashSet::new(),
			workspace: Vec::new(),
			results: Vec::new(),
		}
	}

	pub(crate) fn resolve_container(
		&mut self,
		bounding_rect_creator: &mut VxBoundingRectCreator,
		id: VxWidgetId,
		rect: VxRect,
		widgets: &mut VxGenVector<Box<dyn VxWidget>>,
	) {
		if self.computed_rects.contains_key(&id) { return; }

		self.computed_rects.insert(id, rect);

		let ((layout_func, context), children) = {
			let Some(widget) = widgets.get(id) else { return; };
			let Some(layout_widget) = widget.as_box_layout() else { return; };
			let children = if widget.children().is_empty() { None } else { Some(widget.children().clone()) };
			(layout_widget.layout_fn(), children)
		};

		let Some(children) = children else { return; };

		layout_func(
			&context,
			bounding_rect_creator,
			rect,
			&children,
			widgets,
			&mut self.workspace,
			&mut self.results,
		);

		self.workspace.clear();

		for (child_id, child_rect) in std::mem::take(&mut self.results) {
			if let Some(widget) = widgets.get(child_id) {
				if widget.as_box_layout().is_some() {
					self.resolve_container(
						bounding_rect_creator,
						child_id,
						child_rect,
						widgets
					);
				} else {
					self.computed_rects.insert(child_id, child_rect);
				}
			}
		}
	}

	#[inline]
	pub(crate) fn take_computed_rects(&mut self) -> AHashMap<VxWidgetId, VxRect> {
		std::mem::take(&mut self.computed_rects)
	}

	#[inline]
	pub(crate) fn clear_cache(&mut self) {
		self.computed_rects.clear();
	}

	#[inline]
	pub(crate) fn add_need_update_layout_id(&mut self, id: VxWidgetId) {
		self.need_update_layout_id.insert(id);
	}
	#[inline]
	pub(crate) fn take_need_update_layout_id(&mut self) -> AHashSet<VxWidgetId> {
		std::mem::take(&mut self.need_update_layout_id)
	}
}