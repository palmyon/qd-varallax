use qd_varallax_macro::{VxBoxLayoutImpl, VxWidgetImpl};

use qd_varallax_core::{
	abstracts::{abstract_layouts::VxLayoutSizePolicy, prelude::*}, painter::painter::VxPainter, types::prelude::*,
};

#[derive(VxWidgetImpl, VxBoxLayoutImpl)]
pub struct VxVBoxLayoutWidget {
	#[attr(context)]
	context: VxWidgetContext,
	#[attr_layout(context)]
	layout_context: VxBoxLayoutContext,
}

impl VxWidget for VxVBoxLayoutWidget {
	fn size_constraints(&mut self, _: &mut VxBoundingRectCreator) -> VxLayoutSizeConstraints {
		VxLayoutSizeConstraints::new(
			VxSize::from_i32(1, 1),
			VxSize::from_i32(1, 1),
			VxSize::MAX
		)
	}
	fn paint(&mut self, painter: &mut VxPainter, palette: &qd_varallax_core::types::style::VxColorPalette) {
		let _ = painter;
		let _ = palette;
	}
	#[inline]
	fn as_box_layout(&self) -> Option<&dyn VxBoxLayout> {
		Some(self)
	}
	#[inline]
	fn as_box_layout_mut(&mut self) -> Option<&mut dyn VxBoxLayout> {
		Some(self)
	}
}

impl VxBoxLayout for VxVBoxLayoutWidget {
	#[inline]
	fn layout_fn(&self) -> (
			fn(
				&VxBoxLayoutContext,
				&mut VxBoundingRectCreator<'_>,
				VxRect, &[VxWidgetId],
				&mut VxGenVector<Box<dyn VxWidget>>,
				&mut Vec<qd_varallax_core::abstracts::abstract_layouts::VxLayoutChildMeta>,
				&mut Vec<(VxWidgetId, VxRect)>,
			),
			VxBoxLayoutContext
		)
	{
		(Self::calc_layout, self.layout_context)
	}
}

impl VxBoxLayoutCalcrator for VxVBoxLayoutWidget {
	fn calc_layout(
			ctx: &VxBoxLayoutContext,
			bounding_rect_creator: &mut VxBoundingRectCreator,
			own_rect: VxRect,
			children: &[VxWidgetId],
			widgets: &mut VxGenVector<Box<dyn VxWidget>>,
			child_meta_workspace: &mut Vec<qd_varallax_core::abstracts::abstract_layouts::VxLayoutChildMeta>,
			results: &mut Vec<(VxWidgetId, VxRect)>,
		)
	{
		if children.is_empty() {
			return;
		}

		let spacing = ctx.spacing();
		let padding = ctx.padding();
		let main_align = ctx.main_alignment();
		let cross_align = ctx.cross_alignment();

		let inner_x = padding;
		let inner_y = padding;
		let inner_w = (own_rect.width() - padding * 2.0).max(0.0);
		let inner_h = (own_rect.height() - padding * 2.0).max(0.0);

		let mut total_fixed_height = 0.0;
		let mut expanding_count = 0;

		for &child_id in children {
			let Some(widget) = widgets.get_mut(child_id) else { continue; };
			let policy = widget.size_policy();
			let constraints = widget.size_constraints(bounding_rect_creator);

			let initial_h = constraints.preferred_size()
				.height().clamp(constraints.min_size().height(), constraints.max_size().height());
			
			if policy.vertical_policy() == VxSizePolicy::Expanding {
				expanding_count += 1;
			}

			total_fixed_height += initial_h;

			child_meta_workspace.push(VxLayoutChildMeta::new(
				child_id,
				policy,
				constraints,
				VxSize::new(constraints.preferred_size().width(), initial_h)
			));
		}

		let total_spacing = spacing * (child_meta_workspace.len() as f32 - 1.0).max(0.0);
		let free_space = inner_h - total_fixed_height - total_spacing;

		let mut extra_h_per_expanding = 0.0;
		let mut extra_h_per_all = 0.0;

		if free_space > 0.0 {
			if expanding_count > 0 {
				extra_h_per_expanding = free_space / expanding_count as f32;
			} else if main_align == VxAlignment::Stretch {
				extra_h_per_all = free_space / child_meta_workspace.len() as f32;
			}
		}

		for meta in child_meta_workspace.iter_mut() {
			let mut add_h = 0.0;
			if meta.policy().vertical_policy() == VxSizePolicy::Expanding {
				add_h += extra_h_per_expanding;
			}
			add_h += extra_h_per_all;

			meta.set_computed_size(VxSize::new(
				meta.computed_size().width(),
				(meta.computed_size().height() + add_h)
					.clamp(meta.constraints().min_size().height(), meta.constraints().max_size().height()),
			));
		}

		let total_final_height = child_meta_workspace.iter()
			.map(|meta| meta.computed_size().height())
			.sum::<f32>();
		let remaining_space = (inner_h - total_final_height).max(0.0);

		let mut current_y = inner_y + match main_align {
			VxAlignment::Start | VxAlignment::Stretch => 0.0,
			VxAlignment::Center => remaining_space * 0.5,
			VxAlignment::End => remaining_space
		};

		for meta in child_meta_workspace.drain(..) {
			let child_w = if meta.policy().horizontal_policy() == VxSizePolicy::Expanding || cross_align == VxAlignment::Stretch {
				inner_w.clamp(meta.constraints().min_size().width(), meta.constraints().max_size().width())
			} else {
				meta.constraints().preferred_size().width()
					.clamp(meta.constraints().min_size().width(), meta.constraints().max_size().width())
			};

			let child_x = match cross_align {
				VxAlignment::Start | VxAlignment::Stretch => inner_x,
				VxAlignment::Center => inner_x + (inner_w - child_w) * 0.5,
				VxAlignment::End => inner_x + inner_w - child_w,
			};

			results.push((
				meta.id(),
				VxRect::new(child_x, current_y, child_w, meta.computed_size().height())
			));

			current_y += meta.computed_size().height() + spacing;
		}
	}
}

impl VxVBoxLayoutWidget {
	pub fn new(parent: Option<VxWidgetId>) -> Self {
		let mut layout_context = VxBoxLayoutContext::new();
		layout_context.set_orientation(VxOrientation::Vertical);
		let mut context = VxWidgetContext::new(parent);
		context.set_z_value(-5);
		context.set_size_policy(VxLayoutSizePolicy::new(VxSizePolicy::Expanding, VxSizePolicy::Expanding));
		Self {
			context,
			layout_context,
		}
	}
}


#[derive(VxWidgetImpl, VxBoxLayoutImpl)]
pub struct VxHBoxLayoutWidget {
	#[attr(context)]
	context: VxWidgetContext,
	#[attr_layout(context)]
	layout_context: VxBoxLayoutContext,
}

impl VxWidget for VxHBoxLayoutWidget {
	fn size_constraints(&mut self, _: &mut VxBoundingRectCreator) -> VxLayoutSizeConstraints {
		VxLayoutSizeConstraints::new(
			VxSize::from_i32(1, 1),
			VxSize::from_i32(1, 1),
			VxSize::MAX,
		)
	}
	fn paint(&mut self, painter: &mut VxPainter, palette: &qd_varallax_core::types::style::VxColorPalette) {
		let _ = painter;
		let _ = palette;
	}
	fn as_box_layout(&self) -> Option<&dyn VxBoxLayout> {
		Some(self)
	}
	fn as_box_layout_mut(&mut self) -> Option<&mut dyn VxBoxLayout> {
		Some(self)
	}
}

impl VxBoxLayout for VxHBoxLayoutWidget {
	fn layout_fn(&self) -> (
			fn(
				&VxBoxLayoutContext,
				&mut VxBoundingRectCreator<'_>,
				VxRect, &[VxWidgetId],
				&mut VxGenVector<Box<dyn VxWidget>>,
				&mut Vec<qd_varallax_core::abstracts::abstract_layouts::VxLayoutChildMeta>,
				&mut Vec<(VxWidgetId, VxRect)>,
			),
			VxBoxLayoutContext
		)
	{
		(Self::calc_layout, self.layout_context)
	}
}

impl VxBoxLayoutCalcrator for VxHBoxLayoutWidget {
	fn calc_layout(
			ctx: &VxBoxLayoutContext,
			bounding_rect_creator: &mut VxBoundingRectCreator,
			own_rect: VxRect,
			children: &[VxWidgetId],
			widgets: &mut VxGenVector<Box<dyn VxWidget>>,
			child_meta_workspace: &mut Vec<qd_varallax_core::abstracts::abstract_layouts::VxLayoutChildMeta>,
			results: &mut Vec<(VxWidgetId, VxRect)>,
		)
	{
		if children.is_empty() {
			return;
		}

		let spacing = ctx.spacing();
		let padding = ctx.padding();
		let main_align = ctx.main_alignment();
		let cross_align = ctx.cross_alignment();

		let inner_x = padding;
		let inner_y = padding;
		let inner_w = (own_rect.width() - padding * 2.0).max(0.0);
		let inner_h = (own_rect.height() - padding * 2.0).max(0.0);

		let mut total_fixed_width = 0.0;
		let mut expanding_count = 0;

		for &child_id in children {
			let Some(widget) = widgets.get_mut(child_id) else { continue; };
			let policy = widget.size_policy();
			let constraints = widget.size_constraints(bounding_rect_creator);

			let initial_w = constraints.preferred_size()
				.width().clamp(constraints.min_size().width(), constraints.max_size().width());
			
			if policy.horizontal_policy() == VxSizePolicy::Expanding {
				expanding_count += 1;
			}

			total_fixed_width += initial_w;

			child_meta_workspace.push(VxLayoutChildMeta::new(
				child_id,
				policy,
				constraints,
				VxSize::new(initial_w, constraints.preferred_size().height())
			));
		}

		let total_spacing = spacing * (child_meta_workspace.len() as f32 - 1.0).max(0.0);
		let free_space = inner_w - total_fixed_width - total_spacing;

		let mut extra_w_per_expanding = 0.0;
		let mut extra_w_per_all = 0.0;

		if free_space > 0.0 {
			if expanding_count > 0 {
				extra_w_per_expanding = free_space / expanding_count as f32;
			} else if main_align == VxAlignment::Stretch {
				extra_w_per_all = free_space / child_meta_workspace.len() as f32;
			}
		}

		for meta in child_meta_workspace.iter_mut() {
			let mut add_w = 0.0;
			if meta.policy().horizontal_policy() == VxSizePolicy::Expanding {
				add_w += extra_w_per_expanding;
			}
			add_w += extra_w_per_all;

			meta.set_computed_size(VxSize::new(
				(meta.computed_size().width() + add_w)
					.clamp(meta.constraints().min_size().width(), meta.constraints().max_size().width()),
				meta.computed_size().height()
			));
		}

		let total_final_width = child_meta_workspace.iter()
			.map(|meta| meta.computed_size().width())
			.sum::<f32>();
		let remaining_space = (inner_w - total_final_width).max(0.0);

		let mut current_x = inner_x + match main_align {
			VxAlignment::Start | VxAlignment::Stretch => 0.0,
			VxAlignment::Center => remaining_space * 0.5,
			VxAlignment::End => remaining_space
		};

		for meta in child_meta_workspace.drain(..) {
			let child_h = if meta.policy().vertical_policy() == VxSizePolicy::Expanding || cross_align == VxAlignment::Stretch {
				inner_h.clamp(meta.constraints().min_size().height(), meta.constraints().max_size().height())
			} else {
				meta.constraints().preferred_size().height()
					.clamp(meta.constraints().min_size().height(), meta.constraints().max_size().height())
			};

			let child_y = match cross_align {
				VxAlignment::Start | VxAlignment::Stretch => inner_y,
				VxAlignment::Center => inner_y + (inner_h - child_h) * 0.5,
				VxAlignment::End => inner_y + inner_h - child_h,
			};

			results.push((
				meta.id(),
				VxRect::new(current_x, child_y, meta.computed_size().width(), child_h)
			));

			current_x += meta.computed_size().width() + spacing;
		}
	}
}

impl VxHBoxLayoutWidget {
	#[inline]
	pub fn new(parent: Option<VxWidgetId>) -> Self {
		let mut layout_context = VxBoxLayoutContext::new();
		layout_context.set_orientation(VxOrientation::Horizontal);
		let mut context = VxWidgetContext::new(parent);
		context.set_z_value(-5);
		context.set_size_policy(VxLayoutSizePolicy::new(VxSizePolicy::Expanding, VxSizePolicy::Expanding));
		Self {
			context,
			layout_context,
		}
	}
}