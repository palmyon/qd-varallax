use ahash::{AHashMap, AHashSet};
use parry2d::{
	bounding_volume::Aabb,
	math::Vec2,
	partitioning::{
		Bvh,
		BvhWorkspace
	}
};

use crate::{
	types::{
		gen_vector::VxGenIndexWrapper,
		geometry::{
			VxRect,
			VxVec2
		}
	},
	utils::VxUtilConverter
};

pub struct VxBvhIndex<T: VxGenIndexWrapper> {
	tree: Bvh,
	workspace: BvhWorkspace,
	id_map: AHashMap<u32, T>,
}

impl<T: VxGenIndexWrapper> VxBvhIndex<T> {
	#[inline]
	pub fn new() -> Self {
		Self {
			tree: Bvh::new(),
			workspace: BvhWorkspace::default(),
			id_map: AHashMap::new(),
		}
	}

	#[inline]
	pub fn insert(&mut self, id: T, rect: VxRect) {
		self.tree.insert(
			VxUtilConverter::rect_to_aabb(rect),
			id.raw_index_u32()
		);
		self.id_map.insert(id.raw_index_u32(), id);
	}

	pub fn update_at(&mut self, id: T, rect: VxRect) {
		self.tree.insert_or_update_partially(
			VxUtilConverter::rect_to_aabb(rect),
			id.raw_index_u32(),
			0.0
		);
		self.id_map.insert(id.raw_index_u32(), id);
	}

	#[inline]
	pub fn optimize(&mut self) {
		self.tree.refit(&mut self.workspace);
		self.tree.optimize_incremental(&mut self.workspace);
	}

	pub fn hit_test(&self, point: VxVec2) -> Vec<T> {
		let pos = Vec2::new(point.x(), point.y());
		let point_aabb = Aabb::new(pos, pos);
		self.tree.intersect_aabb(&point_aabb)
			.filter_map(|data_id| {
				self.id_map.get(&data_id).copied()
			})
			.collect()
	}

	pub fn rebuild_bvh(&mut self, widgets: &[(T, VxRect)]) {
		let leaves_iter = widgets.iter()
			.map(|(id, rect)| {
				(id.raw_index(), VxUtilConverter::rect_to_aabb(*rect))
			}
		);
		self.tree = Bvh::from_iter(Default::default(), leaves_iter);
		self.id_map.clear();
		self.id_map.reserve(widgets.len());
		for (id, _) in widgets {
			self.id_map.insert(id.raw_index_u32(), *id);
		}

		self.tree.refit(&mut self.workspace);
	}

	pub fn remove(&mut self, id: T) {
		self.id_map.remove(&id.raw_index_u32());
		self.tree.remove(id.raw_index_u32());
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxHbvhAffiliationNew<T: VxGenIndexWrapper> {
	Flat,
	Hierarchical { owner: T }
}

pub struct VxHBvhNew<T: VxGenIndexWrapper> {
	flat: VxBvhIndex<T>,
	hierarchical: AHashMap<T, VxBvhIndex<T>>,
	need_update_bvh: AHashSet<VxHbvhAffiliationNew<T>>,
}

impl<T: VxGenIndexWrapper> VxHBvhNew<T> {
	pub fn new() -> Self {
		Self {
			flat: VxBvhIndex::new(),
			hierarchical: AHashMap::new(),
			need_update_bvh: AHashSet::new()
		}
	}

	#[inline]
	pub fn flat(&self) -> &VxBvhIndex<T> { &self.flat }
	#[inline]
	pub fn flat_mut(&mut self) -> &mut VxBvhIndex<T> { &mut self.flat }
	#[inline]
	pub fn hierarchical(&self) -> &AHashMap<T, VxBvhIndex<T>> { &self.hierarchical }
	#[inline]
	pub fn hierarchical_mut(&mut self) -> &mut AHashMap<T, VxBvhIndex<T>> { &mut self.hierarchical }
	#[inline]
	pub fn need_update_bvh(&self) -> &AHashSet<VxHbvhAffiliationNew<T>> { &self.need_update_bvh }
	#[inline]
	pub fn need_update_bvh_mut(&mut self) -> &mut AHashSet<VxHbvhAffiliationNew<T>> { &mut self.need_update_bvh }
	
	#[inline]
	pub fn get_hierarchical(&self, index: T) -> Option<&VxBvhIndex<T>> {
		self.hierarchical().get(&index)
	}
	#[inline]
	pub fn get_hierarchical_mut(&mut self, index: T) -> Option<&mut VxBvhIndex<T>> {
		self.hierarchical_mut().get_mut(&index)
	}

	#[inline]
	pub fn add_hierarchical_index(&mut self, index: T) {
		self.hierarchical_mut().insert(index, VxBvhIndex::new());
	}
	#[inline]
	pub fn remove_hierarchical_index(&mut self, index: T) {
		self.hierarchical_mut().remove(&index);
	}

	#[inline]
	pub fn add_need_update_bvh(&mut self, affiliation: VxHbvhAffiliationNew<T>) {
		self.need_update_bvh.insert(affiliation);
	}
}