use crate::linalg::Vector;

use std::collections::BTreeMap;
use std::fmt::Display;

use feanor_math::divisibility::Domain;
use feanor_math::homomorphism::Homomorphism;
use rayon::iter::*;
use itertools::*;
use feanor_math::ring::*;

/// A sparse `Vector` implementation with `Ord` keys.
/// Useful when vectors are sparse and the basis is too large to store an index for.
pub struct BTreeVector<G, T, R> {
	data: BTreeMap<G, T>,
	ring: R
}
impl<G: Ord + Clone, R: RingStore + Copy> Clone for BTreeVector<G, El<R>, R> {
	fn clone(&self) -> Self {
		let data = self.data.iter().map(|(k, v)| {
			(k.clone(), self.ring.clone_el(v))
		}).collect();
		Self { data, ring: self.ring }
	}
}
impl<G: Ord, T, R> std::ops::Index<&G> for BTreeVector<G, T, R> {
	type Output = T;
	fn index(&self, index: &G) -> &T {
		&self.data[index]
	}
}
impl<G: Ord + Display, R: RingStore> Display for BTreeVector<G, El<R>, R> {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		let s = self.data.iter()
			.map(|(s, coef)| format!("({})*{}", self.ring.format(coef), s))
			.join(" + ");
		if s.len() > 0 {
			write!(f, "{}", s)
		} else {
			write!(f, "0")
		}
	}
}
impl<G: Ord + PartialEq, R: RingStore> PartialEq for BTreeVector<G, El<R>, R> {
	fn eq(&self, other: &Self) -> bool {
		if self.data.len() != other.data.len() { return false; }
		self.data.iter().all(|(s, x)| {
			if let Some(y) = other.data.get(s) {
				self.ring.eq_el(x, y)
			} else {
				false
			}
		})
	}
}
impl<G: Ord + Eq, R: RingStore> Eq for BTreeVector<G, El<R>, R> {}
impl<'a, G: Ord, R: RingStore> IntoIterator for &'a BTreeVector<G, El<R>, R> {
	type Item = (&'a G, &'a El<R>);
	type IntoIter = std::collections::btree_map::Iter<'a, G, El<R>>;
	fn into_iter(self) -> Self::IntoIter {
		self.data.iter()
	}
}
impl<G: Ord, R: RingStore> IntoIterator for BTreeVector<G, El<R>, R> {
	type Item = (G, El<R>);
	type IntoIter = std::collections::btree_map::IntoIter<G, El<R>>;
	fn into_iter(self) -> Self::IntoIter {
		self.data.into_iter()
	}
}
impl<G: Ord + Clone, R: RingStore> Vector<G, El<R>, R> for BTreeVector<G, El<R>, R> {
	fn ring(&self) -> &R { &self.ring }
	fn set(&mut self, k: G, coef: El<R>) {
		if self.ring.is_zero(&coef) {
			self.data.remove(&k);
		} else {
			self.data.insert(k, coef);
		}
	}
	fn add(&mut self, k: G, coef: El<R>) {
		if let Some(x) = self.data.get_mut(&k) {
			self.ring.add_assign(x, coef);
			if self.ring.is_zero(x) {
				self.data.remove(&k);
			}
		} else {
			self.data.insert(k, coef);
		}
	}
	fn sub(&mut self, k: G, coef: El<R>) {
		if let Some(x) = self.data.get_mut(&k) {
			self.ring.sub_assign(x, coef);
			if self.ring.is_zero(x) {
				self.data.remove(&k);
			}
		} else {
			self.data.insert(k, self.ring.negate(coef));
		}
	}
	fn add_assign(&mut self, rhs: &Self) {
		for (s, coef) in rhs.data.iter() {
			self.add(s.clone(), self.ring.clone_el(coef));
		}
	}
	fn sub_assign(&mut self, rhs: &Self) {
		for (s, coef) in rhs.data.iter() {
			self.sub(s.clone(), self.ring.clone_el(coef));
		}
	}
	fn add_assign_mul(&mut self, rhs: &Self, mul: &El<R>) {
		for (s, coef) in rhs.data.iter() {
			self.add(s.clone(), self.ring.mul_ref(coef, mul));
		}
	}
	fn sub_assign_mul(&mut self, rhs: &Self, mul: &El<R>) {
		for (s, coef) in rhs.data.iter() {
			self.sub(s.clone(), self.ring.mul_ref(coef, mul));
		}
	}
	fn mul_assign_general(&mut self, mul: &El<R>) {
		if self.ring.is_zero(mul) {
			self.data.clear();
		} else {
			for (_, coef) in self.data.iter_mut() {
				self.ring.mul_assign_ref(coef, mul);
			}
			// possible zero divisors
			self.data.retain(|_, val| { !self.ring.is_zero(val) });
		}
	}
	fn mul_assign(&mut self, mul: &El<R>) where R::Type: Domain {
		if self.ring.is_zero(mul) {
			self.data.clear();
		} else {
			for (_, coef) in self.data.iter_mut() {
				self.ring.mul_assign_ref(coef, mul);
			}
			// no zero divisors
		}
	}
	fn dot(&self, rhs: &Self) -> El<R> {
		self.data.iter()
			.filter_map(|(k, val)| {
				rhs.get(k).map(|other_val| self.ring.mul_ref(val, other_val))
			})
			.reduce(|mut a, b| {
				self.ring.add_assign(&mut a, b);
				a
			})
			.unwrap_or_else(|| self.ring.zero())
	}
	fn dot_in<R2: RingBase + ?Sized, H: Homomorphism<R::Type, R2>>(&self, hom: H, rhs: &Self) -> R2::Element {
		self.data.iter()
			.filter_map(|(k, val)| {
				rhs.get(k).map(|other_val| {
					let a = hom.map_ref(val);
					let b = hom.map_ref(other_val);
					hom.codomain().mul(a, b)
				})
			})
			.reduce(|mut a, b| {
				hom.codomain().add_assign(&mut a, b);
				a
			})
			.unwrap_or_else(|| hom.codomain().zero())
	}
	fn par_add_assign(&mut self, rhs: &Self) where G: Sync, El<R>: Sync + Send, R: Sync {
		for (s, _) in rhs.data.iter() {
			if !self.data.contains_key(s) {
				self.data.insert(s.clone(), self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.add_assign_ref(val, other_val);
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_sub_assign(&mut self, rhs: &Self) where G: Sync, El<R>: Sync + Send, R: Sync {
		for (s, _) in rhs.data.iter() {
			if !self.data.contains_key(s) {
				self.data.insert(s.clone(), self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.sub_assign_ref(val, other_val);
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_add_assign_mul(&mut self, rhs: &Self, mul: &El<R>) where G: Sync, El<R>: Sync + Send, R: Sync {
		for (s, _) in rhs.data.iter() {
			if !self.data.contains_key(s) {
				self.data.insert(s.clone(), self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.add_assign(val, self.ring.mul_ref(other_val, mul));
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_sub_assign_mul(&mut self, rhs: &Self, mul: &El<R>) where G: Sync, El<R>: Sync + Send, R: Sync {
		for (s, _) in rhs.data.iter() {
			if !self.data.contains_key(s) {
				self.data.insert(s.clone(), self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.sub_assign(val, self.ring.mul_ref(other_val, mul));
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_mul_assign_general(&mut self, mul: &El<R>) where G: Sync, El<R>: Sync + Send, R: Sync {
		if self.ring.is_zero(mul) {
			self.data.clear();
		} else {
			self.data.par_iter_mut().for_each(|(_, coef)| {
				self.ring.mul_assign_ref(coef, mul);
			});
			// possible zero divisors
			self.data.retain(|_, val| { !self.ring.is_zero(val) });
		}
	}
	fn par_mul_assign(&mut self, mul: &El<R>) where G: Sync, El<R>: Sync + Send, R: Sync, R::Type: Domain {
		if self.ring.is_zero(mul) {
			self.data.clear();
		} else {
			self.data.par_iter_mut().for_each(|(_, coef)| {
				self.ring.mul_assign_ref(coef, mul);
			});
			// no zero divisors
		}
	}
	fn par_dot(&self, rhs: &Self) -> El<R> where G: Sync, El<R>: Sync + Send, R: Sync {
		self.data.par_iter()
			.filter_map(|(i, val)| {
				rhs.get(i).map(|other_val| self.ring.mul_ref(val, other_val))
			})
			.reduce(|| { self.ring.zero() }, |mut a, b| {
				self.ring.add_assign(&mut a, b);
				a
			})
	}
	fn par_dot_in<
		R2: RingBase + ?Sized,
		H: Homomorphism<R::Type, R2>
	>(&self, hom: H, rhs: &Self) -> R2::Element where
		G: Sync,
		El<R>: Sync + Send,
		R: Sync,
		H: Sync,
		H::CodomainStore: Sync,
		R2::Element: Sync + Send
	{
		self.data.par_iter()
			.filter_map(|(i, val)| {
				rhs.get(i).map(|other_val| {
					let a = hom.map_ref(val);
					let b = hom.map_ref(other_val);
					hom.codomain().mul(a, b)
				})
			})
			.reduce(|| { hom.codomain().zero() }, |mut a, b| {
				hom.codomain().add_assign(&mut a, b);
				a
			})
	}
}
impl<G: Ord + Clone, R: RingStore> BTreeVector<G, El<R>, R> {
	pub fn new(ring: R) -> Self {
		Self {
			data: Default::default(),
			ring
		}
	}
	pub fn one(ring: R, s: G) -> Self {
		let mut data = BTreeMap::new();
		data.insert(s, ring.one());
		Self { data, ring }
	}
	pub fn get(&self, s: &G) -> Option<&El<R>> {
		self.data.get(s)
	}
	pub fn len(&self) -> usize {
		self.data.len()
	}
	pub fn pop_first(&mut self) -> Option<(G, El<R>)> {
		self.data.pop_first()
	}
	pub fn pop_last(&mut self) -> Option<(G, El<R>)> {
		self.data.pop_last()
	}
	pub fn iter(&self) -> <&Self as IntoIterator>::IntoIter {
		self.into_iter()
	}
}
