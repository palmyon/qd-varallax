use std::collections::HashSet;

use ahash::{AHashMap, AHashSet, HashMap, HashMapExt};
use parry2d::{bounding_volume::Aabb, math::Vec2};

use crate::types::geometry::VxRect;



pub struct VxUtilConverter;

impl VxUtilConverter {
	pub fn rect_to_aabb(rect: VxRect) -> Aabb {
		let left_top = rect.left_top();
		let right_bottom = rect.right_bottom();
		Aabb::new(
			Vec2::new(
				left_top.x(),
				left_top.y()
			),
			Vec2::new(
				right_bottom.x(),
				right_bottom.y()
			)
		)
	}
}

pub trait VxWithCapacityCollection: Default {
	fn _with_capacity(capacity: usize) -> Self;
	fn _capacity(&self) -> usize;
}
pub trait VxTakeKeepingCapacityExt: VxWithCapacityCollection {
	fn take_keeping_capacity(&mut self) -> Self {
		take_keeping_capacity(self)
	}
}

impl<T> VxWithCapacityCollection for Vec<T> {
	#[inline]
	fn _with_capacity(capacity: usize) -> Self {
		Vec::with_capacity(capacity)
	}
	#[inline]
	fn _capacity(&self) -> usize {
		self.capacity()
	}
}
impl<T> VxTakeKeepingCapacityExt for Vec<T> {}

impl<K, V> VxWithCapacityCollection for HashMap<K, V> {
	#[inline]
	fn _with_capacity(capacity: usize) -> Self {
		HashMap::with_capacity(capacity)
	}
	#[inline]
	fn _capacity(&self) -> usize {
		self.capacity()
	}
}
impl<K, V> VxTakeKeepingCapacityExt for HashMap<K, V> {}

impl<T> VxWithCapacityCollection for HashSet<T> {
	#[inline]
	fn _with_capacity(capacity: usize) -> Self {
		HashSet::with_capacity(capacity)
	}
	#[inline]
	fn _capacity(&self) -> usize {
		self.capacity()
	}
}
impl<T> VxTakeKeepingCapacityExt for HashSet<T> {}

impl<K, V> VxWithCapacityCollection for AHashMap<K, V> {
	#[inline]
	fn _with_capacity(capacity: usize) -> Self {
		AHashMap::with_capacity(capacity)
	}
	#[inline]
	fn _capacity(&self) -> usize {
		self.capacity()
	}
}
impl<K, V> VxTakeKeepingCapacityExt for AHashMap<K, V> {}

impl<T> VxWithCapacityCollection for AHashSet<T> {
	#[inline]
	fn _with_capacity(capacity: usize) -> Self {
		AHashSet::with_capacity(capacity)
	}
	#[inline]
	fn _capacity(&self) -> usize {
		self.capacity()
	}
}
impl<T> VxTakeKeepingCapacityExt for AHashSet<T> {}

impl VxWithCapacityCollection for String {
	#[inline]
	fn _with_capacity(capacity: usize) -> Self {
		String::with_capacity(capacity)
	}
	fn _capacity(&self) -> usize {
		self.capacity()
	}
}
impl VxTakeKeepingCapacityExt for String {}

#[inline]
pub fn take_keeping_capacity<T: VxWithCapacityCollection>(dest: &mut T) -> T {
	let capacity = dest._capacity();
	std::mem::replace(dest, T::_with_capacity(capacity))
}