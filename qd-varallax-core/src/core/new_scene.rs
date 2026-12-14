use std::{cell::RefCell, rc::Rc};

use ahash::{AHashMap, AHashSet};

use crate::{
	abstracts::{
		abstract_layouts::VxLayoutResolver,
		new_abstract_widget::{
			VxDirtyCommandSenderNew,
			VxDirtyFlagNew,
			VxWidgetContextWrapExtNew,
			VxWidgetHbvhContext,
			VxWidgetIdNew,
			VxWidgetNew
		}
	}, core::{
		bvh_index::VxHBvhNew,
		resource::VxAppResource
	}, painter::painter::VxPainter, types::{
		event::{
			VxWidgetKeyEvent,
			VxWidgetMouseWheelEvent,
			VxWindowKeyEvent,
			VxWindowMouseEvent,
			VxWindowMouseWheelEvent
		}, prelude::*, render_commands::VxDirtyCheckResult
	},
};


struct VxSelectWidgetContainer {
	selected_single: Option<VxWidgetIdNew>,
	selected: AHashSet<VxWidgetIdNew>,
	hovered: Option<VxWidgetIdNew>,
	grabbing: Option<VxWidgetIdNew>,
	last_hit_widget: Option<VxWidgetIdNew>,
}
impl VxSelectWidgetContainer {
	pub fn new() -> Self {
		Self {
			selected_single: None,
			selected: AHashSet::new(),
			hovered: None,
			grabbing: None,
			last_hit_widget: None,
		}
	}
	#[inline]
	pub fn selected_single(&self) -> Option<VxWidgetIdNew> { self.selected_single }
	#[inline]
	pub fn selected(&self) -> &AHashSet<VxWidgetIdNew> { &self.selected }
	#[inline]
	pub fn hovered(&self) -> Option<VxWidgetIdNew> { self.hovered }
	#[inline]
	pub fn grabbing(&self) -> Option<VxWidgetIdNew> { self.grabbing }
	#[inline]
	pub fn last_hit_widget(&self) -> Option<VxWidgetIdNew> { self.last_hit_widget }
	#[inline]
	pub fn set_selected_single(&mut self, selected: Option<VxWidgetIdNew>) {
		self.selected_single = selected;
	}
	#[inline]
	pub fn add_selected(&mut self, selected: VxWidgetIdNew) {
		self.selected.insert(selected);
	}
	#[inline]
	pub fn remove_selected(&mut self, id: VxWidgetIdNew) {
		self.selected.remove(&id);
	}
	#[inline]
	pub fn set_hovered(&mut self, hovered: Option<VxWidgetIdNew>) {
		self.hovered = hovered;
	}
	#[inline]
	pub fn set_grabbing(&mut self, grabbing: Option<VxWidgetIdNew>) {
		self.grabbing = grabbing;
	}
	#[inline]
	pub fn set_last_hit_widget(&mut self, last: Option<VxWidgetIdNew>) {
		self.last_hit_widget = last;
	}

	#[inline]
	pub fn clear_selected(&mut self) {
		self.selected.clear();
	}
	#[inline]
	pub fn take_selected(&mut self) -> AHashSet<VxWidgetIdNew> {
		std::mem::take(&mut self.selected)
	}
}


struct VxHBvhTraverseResult {
	id: VxWidgetIdNew,
	z_value: i32,
	ctx: VxWidgetHbvhContext,
	absolute_pos: VxVec2,
}
impl VxHBvhTraverseResult {
	#[inline]
	pub fn new(id: VxWidgetIdNew, z_value: i32, ctx: VxWidgetHbvhContext, absolute_pos: VxVec2) -> Self {
		Self { id, z_value, ctx, absolute_pos }
	}
	#[inline]
	pub fn decompose(self) -> (VxWidgetIdNew, i32, VxWidgetHbvhContext, VxVec2) {
		(self.id, self.z_value, self.ctx, self.absolute_pos)
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxHitTestCurrentMode {
	HBvh,
	LinearTraverse,
}

pub enum VxHitTestStrategy<T: VxGenIndexWrapper> {
	AutoControl {
		switching_threshold: u32,
		hysteresis: u32,
		hbvh: VxHBvhNew<T>,
		sorted_z_map: Vec<T>,
		clipping_to_parent: bool,
		current_mode: VxHitTestCurrentMode,
	},
	ForceHBvh {
		hbvh: VxHBvhNew<T>,
	},
	ForceLinearTraverse {
		clipping_to_parent: bool,
		sorted_z_map: Vec<T>,
	},
}
impl<T: VxGenIndexWrapper> Default for VxHitTestStrategy<T> {
	fn default() -> Self {
		Self::AutoControl {
			switching_threshold: 1000,
			hysteresis: 100,
			hbvh: VxHBvhNew::new(),
			sorted_z_map: Vec::new(),
			clipping_to_parent: true,
			current_mode: VxHitTestCurrentMode::LinearTraverse
		}
	}
}

pub struct VxSceneNew {
	widgets: VxGenVector<Box<dyn VxWidgetNew>>,
	top_level_widgets: Vec<VxWidgetIdNew>,
	immediate_widgets: Vec<VxWidgetIdNew>,

	input: VxInputState,

	dirty_command_sender: VxDirtyCommandSenderNew,
	dirty_queue: Rc<RefCell<AHashMap<VxWidgetIdNew, VxDirtyFlagNew>>>,

	select_container: VxSelectWidgetContainer,
	hit_test_strategy: VxHitTestStrategy<VxWidgetIdNew>,

	layout_resolver: VxLayoutResolver,
	window_size: VxSize,
}

impl VxSceneNew {
	pub(crate) fn new() -> Self {
		let queue = Rc::new(RefCell::new(AHashMap::new()));
		let queue_clone = queue.clone();
		Self {
			widgets: VxGenVector::new(),
			top_level_widgets: Vec::new(),
			immediate_widgets: Vec::new(),
			input: VxInputState::new(),
			dirty_command_sender: VxDirtyCommandSenderNew::new(move |id, flag| {
				queue_clone.borrow_mut()
					.entry(id)
					.and_modify(|f: &mut VxDirtyFlagNew| f.merge(flag))
					.or_insert(flag);
			}),
			dirty_queue: queue,
			select_container: VxSelectWidgetContainer::new(),
			hit_test_strategy: VxHitTestStrategy::ForceLinearTraverse {
				clipping_to_parent: true,
				sorted_z_map: Vec::new()
			},
			layout_resolver: VxLayoutResolver::new(),
			window_size: VxSize::default(),
		}
	}

	pub(crate) fn check_dirty(&mut self, res: &mut VxAppResource) -> VxDirtyCheckResult {
		let mut result = VxDirtyCheckResult::None;
		let has_immediate = self.has_immediate_widget();
		result
	}
}

impl VxSceneNew {
	#[inline]
	pub fn has_immediate_widget(&self) -> bool {
		!self.immediate_widgets.is_empty()
	}
}

impl VxSceneNew {
	pub(crate) fn paint_event(&mut self, res: &mut VxAppResource, painter: &mut VxPainter, palette: &VxColorPalette) {
		self.top_level_widgets.iter().for_each(|&id| {
			Self::process_paint_widget(&mut self.widgets, id, res, painter, palette);
		});
	}
	pub(crate) fn immediate_paint_event(&mut self, painter: &mut VxPainter) {
		self.immediate_widgets.iter().for_each(|&id| {
			Self::process_immediate_paint_widget(&mut self.widgets, &self.input, painter, id);
		});
	}
	
	fn send_event_to_widget<E>(
		&mut self,
		mut start_id: Option<VxWidgetIdNew>,
		event: &mut E,
		handle: impl Fn(&mut Box<dyn VxWidgetNew>, &mut E) -> VxEventResult
	) {
		while let Some(id) = start_id {
			let Some(widget) = self.widgets.get_mut(id) else { break; };
			let result = handle(widget, event);
			if result == VxEventResult::Accept {
				return;
			}
			start_id = widget.parent();
		}
	}

	pub fn mouse_press_event(&mut self, event: VxWindowMouseEvent) {
		let current_id = self.process_hit_test(event.pos());
		self.select_container.set_selected_single(current_id);
		let mut widget_event = VxWidgetMouseEvent::new(
			VxVec2::default(),
			event.pos(),
			event.mouse_button(),
			event.key_modifiers()
		);
		self.send_event_to_widget(
			current_id,
			&mut widget_event,
			|w, e| {
				e.update_local_pos(e.absolute_pos().to_local(w.absolute_pos()));
				w.mouse_press_event(*e)
		});
		self.input.mouse_buttons_mut().insert(event.mouse_button());
	}

	pub fn mouse_release_event(&mut self, event: VxWindowMouseEvent) {
		let current_id = self.process_hit_test(event.pos());
		self.select_container.set_selected_single(current_id);
		let mut widget_event = VxWidgetMouseEvent::new(
			VxVec2::default(),
			event.pos(),
			event.mouse_button(),
			event.key_modifiers()
		);
		self.send_event_to_widget(
			current_id,
			&mut widget_event,
			|w, e| {
				e.update_local_pos(e.absolute_pos().to_local(w.absolute_pos()));
				w.mouse_release_event(*e)
			}
		);
		self.input.mouse_buttons_mut().remove(&event.mouse_button());
	}

	pub fn mouse_move_event(&mut self, event: VxWindowMouseEvent) {
		let new_hover_id = self.process_hit_test(event.pos());
		let old_hover_id = self.select_container.hovered();

		let mut widget_event = VxWidgetMouseEvent::new(
			VxVec2::default(),
			event.pos(),
			event.mouse_button(),
			event.key_modifiers()
		);
	
		if new_hover_id != old_hover_id {
			if old_hover_id.is_some() {
				self.send_event_to_widget(
					old_hover_id,
					&mut widget_event,
					|w, e| {
						e.update_local_pos(e.absolute_pos().to_local(w.absolute_pos()));
						w.mouse_leave_event(*e)
				});
			}
			if new_hover_id.is_some() {
				self.send_event_to_widget(
					new_hover_id,
					&mut widget_event,
					|w, e| {
						e.update_local_pos(e.absolute_pos().to_local(w.absolute_pos()));
						w.mouse_enter_event(*e)
				});
			}
			self.select_container.set_hovered(new_hover_id);
		}

		self.send_event_to_widget(
			new_hover_id,
			&mut widget_event,
			|w, e| {
				e.update_local_pos(e.absolute_pos().to_local(w.absolute_pos()));
				w.mouse_move_event(*e)
		});
		self.input.set_mouse_pos(event.pos());
	}

	pub fn mouse_wheel_event(&mut self, event: VxWindowMouseWheelEvent) {
		let id = self.process_hit_test(event.pos());
		let mut widget_event = VxWidgetMouseWheelEvent::new(
			VxVec2::default(),
			event.pos(),
			event.wheel_delta(),
			event.key_modifiers()
		);
		self.send_event_to_widget(
			id,
			&mut widget_event,
			|w, e| {
				e.update_local_pos(e.absolute_pos().to_local(w.absolute_pos()));
				w.mouse_wheel_event(*e)
			}
		);
		self.input.set_mouse_wheel_delta(event.wheel_delta());
	}

	pub fn key_press_event(&mut self, event: VxWindowKeyEvent) {
		let id = self.select_container.selected_single();
		let mut widget_event = VxWidgetKeyEvent::new(
			event.key(),
			event.location(),
			true,
			event.is_repeat(),
			event.key_modifiers()
		);
		self.send_event_to_widget(
			id,
			&mut widget_event,
			|w, e| {
				w.key_press_event(*e)
			}
		);
		self.input.keys_mut().insert(event.key());
	}

	pub fn key_release_event(&mut self, event: VxWindowKeyEvent) {
		let id = self.select_container.selected_single();
		let mut widget_event = VxWidgetKeyEvent::new(
			event.key(),
			event.location(),
			false,
			event.is_repeat(),
			event.key_modifiers()
		);
		self.send_event_to_widget(
			id,
			&mut widget_event,
			|w, e| {
				w.key_release_event(*e)
			}
		);
		self.input.keys_mut().remove(&event.key());
	}

	pub fn window_resized_event(&mut self, new_size: VxSize) {
		self.window_size = new_size;
		self.top_level_widgets.iter().for_each(|&id| {
			self.dirty_command_sender.mark_dirty(id, VxDirtyFlagNew::RequestUpdateLayout);
		});

	}
}

impl VxSceneNew {
	fn process_paint_widget(
		widgets: &mut VxGenVector<Box<dyn VxWidgetNew>>,
		id: VxWidgetIdNew,
		res: &mut VxAppResource,
		painter: &mut VxPainter,
		palette: &VxColorPalette
	) {
		let Some(widget) = widgets.get_mut(id) else { return; };
		if !widget.is_visible() {
			return;
		}

		painter.push_transform(widget.local_transform());
		painter.record_transform();
		widget.paint(painter, palette);
		painter.remove_stacked_transform();

		painter.set_vertex_z_value(widget.z_value());

		if widget.has_children() {
			for child in widget.children().clone() {
				Self::process_paint_widget(widgets, child, res, painter, palette);
			}
		}
		painter.pop_transform();
	}

	fn process_immediate_paint_widget(
		widgets: &mut VxGenVector<Box<dyn VxWidgetNew>>,
		input: &VxInputState,
		painter: &mut VxPainter,
		id: VxWidgetIdNew
	) {
		let Some(widget) = widgets.get_mut(id) else { return; };
		if !widget.is_visible() {
			return;
		}
		
		painter.push_transform(widget.absolute_transform());
		painter.record_transform();
		widget.immediate_paint(input, painter);
		painter.remove_stacked_transform();
		painter.pop_transform();

		painter.set_vertex_z_value(widget.z_value());
	}

	fn process_add_widget(&mut self, mut widget: Box<dyn VxWidgetNew>) -> VxWidgetIdNew {
		let id = VxWidgetIdNew::new(self.widgets.vacant_id());

		widget.context_mut().set_widget_id(id);
		widget.context_mut().set_dirty_command_sender(self.dirty_command_sender.clone());
		widget.set_dirty(VxDirtyFlagNew::RebuildAll);

		let children = widget.context_mut().take_children_widgets();
		self.widgets.insert(widget);

		for mut child in children {
			child.set_parent(Some(id));
			let child_id = self.process_add_widget(child);
			self.widgets.get_mut(id).unwrap().add_child(child_id);
		}

		id
	}

	fn process_hit_test(&mut self, pos: VxVec2) -> Option<VxWidgetIdNew> {
		'test_last_hit_widget: {
			if let Some(last_hit_widget) = self.select_container.last_hit_widget() {
				if let Some(widget) = self.widgets.get(last_hit_widget) {
					if !widget.is_visible() {
						break 'test_last_hit_widget;
					}
					if widget.hit_test(pos.to_local(widget.absolute_pos())) {
						return Some(last_hit_widget);
					}
				}
			}
		}
		let result = match &self.hit_test_strategy {
			VxHitTestStrategy::AutoControl { hbvh, clipping_to_parent, sorted_z_map, current_mode, .. } => {
				match current_mode {
					VxHitTestCurrentMode::HBvh => self.process_hbvh_traverse_hit_test(hbvh, pos),
					VxHitTestCurrentMode::LinearTraverse => self.process_linear_traverse_hit_test(*clipping_to_parent, sorted_z_map, pos)
				}
			}
			VxHitTestStrategy::ForceHBvh { hbvh } =>	self.process_hbvh_traverse_hit_test(hbvh, pos),
			VxHitTestStrategy::ForceLinearTraverse { clipping_to_parent, sorted_z_map } => {
				self.process_linear_traverse_hit_test(*clipping_to_parent, sorted_z_map, pos)
			}
		};
		self.select_container.set_last_hit_widget(result);
		result
	}

	fn process_hbvh_traverse_hit_test(&self, target_hbvh: &VxHBvhNew<VxWidgetIdNew>, mut pos: VxVec2) -> Option<VxWidgetIdNew> {
		let mut target_bvh = target_hbvh.flat();
		let mut result = None;

		loop {
			let results = target_bvh.hit_test(pos);
			if results.is_empty() { break; }
			let traverse_result = results.into_iter()
				.filter_map(|id| {
					let widget = self.widgets.get(id)?;
					if !widget.is_visible() { return None; }
					if widget.hit_test(pos.to_local(widget.absolute_pos())) {
						Some(VxHBvhTraverseResult::new(id, widget.z_value(), *widget.hbvh_context(), widget.absolute_pos()))
					} else {
						None
					}
				})
				.max_by_key(|res| res.z_value);

			let Some(traverse_res) = traverse_result else { break; };
			let (id, _, ctx, absolute_pos) = traverse_res.decompose();
			result = Some(id);
			
			if ctx.desire_own_bvh() && let Some(bvh) = target_hbvh.get_hierarchical(id) {
				target_bvh = bvh;
				pos = pos.to_local(absolute_pos);
			} else {
				break;
			}
		}
		result
	}

	fn process_linear_traverse_hit_test(&self, clipping_to_parent: bool, z_map: &Vec<VxWidgetIdNew>, pos: VxVec2) -> Option<VxWidgetIdNew> {
		let mut result = None;
		
		if clipping_to_parent {
			let mut target_widgets = Some(&self.top_level_widgets);
			
			'w: while let Some(widgets) = target_widgets {
				target_widgets = None;
				'f :for &id in widgets.iter().rev() {
					let Some(widget) = self.widgets.get(id) else { continue 'f; };
					if !widget.is_visible() { continue 'f; }
					if widget.hit_test(pos.to_local(widget.absolute_pos())) {
						result = Some(id);
						if widget.has_children() {
							target_widgets = Some(widget.children());
							continue 'w;
						} else {
							break 'w;
						}
					}
				}
			}
		} else {
			for &id in z_map.iter().rev() {
				let Some(widget) = self.widgets.get(id) else { continue; };
				if !widget.is_visible() { continue; }
				if widget.hit_test(pos.to_local(widget.absolute_pos())) {
					result = Some(id);
					break;
				}
			}
		}

		result
	}
}