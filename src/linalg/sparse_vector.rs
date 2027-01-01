use crate::linalg::Vector;

use std::collections::HashMap;
use std::fmt::Display;

use feanor_math::divisibility::Domain;
use feanor_math::field::*;
use feanor_math::homomorphism::Homomorphism;
use feanor_math::ring::*;
use rayon::iter::*;
use itertools::*;

/// A sparse `Vector` implementation.
/// Might require an external index.
pub struct SparseVector<T, R> {
	data: HashMap<usize, T>,
	ring: R
}
impl<R: RingStore + Copy> Clone for SparseVector<El<R>, R> {
	fn clone(&self) -> Self {
		Self {
			data: self.data.iter().map(|(&k, v)| {
				(k, self.ring.clone_el(v))
			}).collect(),
			ring: self.ring
		}
	}
}
impl<R: RingStore> Display for SparseVector<El<R>, R> {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		for (&var_j, coef) in self.data.iter().sorted_by_key(|&(var_j, _)| var_j) {
			write!(f, "({})*x_{} ", self.ring.format(coef), var_j)?;
		}
		Ok(())
	}
}
impl<T, R> std::ops::Index<usize> for SparseVector<T, R> {
	type Output = T;
	fn index(&self, index: usize) -> &T {
		&self.data[&index]
	}
}
impl<R: RingStore> PartialEq for SparseVector<El<R>, R> {
	fn eq(&self, other: &Self) -> bool {
		if self.data.len() != other.data.len() { return false; }
		self.indices().all(|i| {
			let x = &self.data[&i];
			if let Some(y) = other.data.get(&i) {
				self.ring.eq_el(x, y)
			} else {
				false
			}
		})
	}
}
impl<R: RingStore> Eq for SparseVector<El<R>, R> {}
impl<'a, R: RingStore> IntoIterator for &'a SparseVector<El<R>, R> {
	type Item = (usize, &'a El<R>);
	type IntoIter = std::iter::Map<
		std::collections::hash_map::Iter<'a, usize, El<R>>,
		fn((&'a usize, &'a El<R>)) -> (usize, &'a El<R>)
	>;
	fn into_iter(self) -> Self::IntoIter {
		self.data.iter().map(|(&k, v)| (k, v))
	}
}
impl<R: RingStore> IntoIterator for SparseVector<El<R>, R> {
	type Item = (usize, El<R>);
	type IntoIter = std::collections::hash_map::IntoIter<usize, El<R>>;
	fn into_iter(self) -> Self::IntoIter {
		self.data.into_iter()
	}
}
impl<R: RingStore> Vector<usize, El<R>, R> for SparseVector<El<R>, R> {
	fn ring(&self) -> &R { &self.ring }
	fn set(&mut self, k: usize, coef: El<R>) {
		if self.ring.is_zero(&coef) {
			self.data.remove(&k);
		} else {
			self.data.insert(k, coef);
		}
	}
	fn get(&self, i: &usize) -> Option<&El<R>> {
		self.data.get(i)
	}
	fn clear(&mut self) {
		self.data.clear();
	}
	fn add(&mut self, k: usize, coef: El<R>) {
		if let Some(x) = self.data.get_mut(&k) {
			self.ring.add_assign(x, coef);
			if self.ring.is_zero(x) {
				self.data.remove(&k);
			}
		} else {
			self.data.insert(k, coef);
		}
	}
	fn sub(&mut self, k: usize, coef: El<R>) {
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
		for (&i, coef) in rhs.data.iter() {
			self.add(i, self.ring.clone_el(coef));
		}
	}
	fn sub_assign(&mut self, rhs: &Self) {
		for (&i, coef) in rhs.data.iter() {
			self.sub(i, self.ring.clone_el(coef));
		}
	}
	fn add_assign_mul(&mut self, rhs: &Self, mul: &El<R>) {
		for (&i, coef) in rhs.data.iter() {
			self.add(i, self.ring.mul_ref(coef, mul));
		}
	}
	fn sub_assign_mul(&mut self, rhs: &Self, mul: &El<R>) {
		for (&i, coef) in rhs.data.iter() {
			self.sub(i, self.ring.mul_ref(coef, mul));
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
	fn mul_assign(&mut self, mul: &El<R>) where R: RingStore, R::Type: Domain {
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
			.filter_map(|(i, val)| {
				rhs.get(i).map(|other_val| self.ring.mul_ref(val, other_val))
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

	fn par_add_assign(&mut self, rhs: &Self) where El<R>: Sync + Send, R: Sync {
		for (&i, _) in rhs.data.iter() {
			if !self.data.contains_key(&i) {
				self.data.insert(i, self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.add_assign(val, self.ring.clone_el(other_val));
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_sub_assign(&mut self, rhs: &Self) where El<R>: Sync + Send, R: Sync {
		for (&i, _) in rhs.data.iter() {
			if !self.data.contains_key(&i) {
				self.data.insert(i, self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.sub_assign(val, self.ring.clone_el(other_val));
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_add_assign_mul(&mut self, rhs: &Self, mul: &El<R>) where El<R>: Sync + Send, R: Sync {
		for (&i, _) in rhs.data.iter() {
			if !self.data.contains_key(&i) {
				self.data.insert(i, self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.add_assign(val, self.ring.mul_ref(other_val, mul));
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_sub_assign_mul(&mut self, rhs: &Self, mul: &El<R>) where El<R>: Sync + Send, R: Sync {
		for (&i, _) in rhs.data.iter() {
			if !self.data.contains_key(&i) {
				self.data.insert(i, self.ring.zero());
			}
		}
		self.data.par_iter_mut().for_each(|(i, val)| {
			if let Some(other_val) = rhs.data.get(i) {
				self.ring.sub_assign(val, self.ring.mul_ref(other_val, mul));
			}
		});
		self.data.retain(|_, val| { !self.ring.is_zero(val) });
	}
	fn par_mul_assign_general(&mut self, mul: &El<R>) where El<R>: Sync + Send, R: Sync {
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
	fn par_mul_assign(&mut self, mul: &El<R>) where El<R>: Sync + Send, R: Sync, R::Type: Domain {
		if self.ring.is_zero(mul) {
			self.data.clear();
		} else {
			self.data.par_iter_mut().for_each(|(_, coef)| {
				self.ring.mul_assign_ref(coef, mul);
			});
			// no zero divisors
		}
	}
	fn par_dot(&self, rhs: &Self) -> El<R> where El<R>: Sync + Send, R: Sync {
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
impl<R: RingStore> SparseVector<El<R>, R> {
	pub fn new(ring: R) -> Self {
		Self {
			data: Default::default(),
			ring
		}
	}
	pub fn one(ring: R, i: usize) -> Self {
		let mut data = HashMap::new();
		data.insert(i, ring.one());
		Self {
			data,
			ring
		}
	}

	pub fn indices(&self) -> impl Iterator<Item=usize> {
		self.data.iter().map(|(&i, _)| i)
	}
	pub fn len(&self) -> usize {
		self.data.len()
	}
	pub fn remove(&mut self, i: usize) -> Option<El<R>> {
		self.data.remove(&i)
	}

	pub fn normalise_at(&mut self, i: usize) where <R as RingStore>::Type: Field {
		let norm_coef = self.ring.div(&self.ring.one(), &self[i]);
		if !self.ring.is_one(&norm_coef) {
			self.mul_assign(&norm_coef);
		}
	}
}
