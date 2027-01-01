use crate::linalg::Vector;

use std::fmt::Display;
use std::cmp::Ordering;
use std::ops::*;

use feanor_math::homomorphism::Homomorphism;
use feanor_math::ring::{El, RingBase, RingStore};
use feanor_math::rings::zn::zn_static::*;

const ZERO: ZnEl<2> = ZnEl::new(0);
const ONE: ZnEl<2> = ZnEl::new(1);

/// An optimised sparse `Vector` implementation over Z/2Z.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct BitVector {
	data: Vec<u64>
}
impl Display for BitVector {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for &block in self.data.iter() {
			write!(f, "{:064b}", block.reverse_bits())?;
		}
		Ok(())
	}
}
impl PartialEq<u64> for BitVector {
	fn eq(&self, rhs: &u64) -> bool {
		let n = self.data.len();
		if n == 0 {
			*rhs == 0
		} else if n == 1 {
			self.data[0] == *rhs
		} else {
			false
		}
	}
}
impl PartialOrd for BitVector {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}
impl Ord for BitVector {
	fn cmp(&self, other: &Self) -> Ordering {
		self.data.len().cmp(&other.data.len()).then_with(|| {
			self.data.iter().rev().cmp(other.data.iter().rev())
		})
	}
}
impl Index<usize> for BitVector {
	type Output = bool;
	fn index(&self, i: usize) -> &Self::Output {
		let (j, k) = (i / 64, i % 64);
		if j >= self.data.len() {
			return &false;
		}
		if (self.data[j] >> k) & 1 == 1 {
			&true
		} else {
			&false
		}
	}
}
impl AddAssign<&Self> for BitVector {
	fn add_assign(&mut self, rhs: &Self) {
		Vector::add_assign(self, rhs);
	}
}
pub struct BitVectorIter<'a> {
	data: &'a [u64],
	block_i: usize,
	k: usize
}
impl<'a> Iterator for BitVectorIter<'a> {
	type Item = usize;
	fn next(&mut self) -> Option<Self::Item> {
		while self.block_i < self.data.len() {
			let block = self.data[self.block_i];
			while self.k < 64 {
				let k = self.k;
				self.k += 1;
				if (block >> k) & 1 == 1 {
					return Some(self.block_i * 64 + k);
				}
			}
			self.k = 0;
			self.block_i += 1;
		}
		None
	}
}
impl<'a> IntoIterator for &'a BitVector {
	type Item = usize;
	type IntoIter = BitVectorIter<'a>;
	fn into_iter(self) -> Self::IntoIter {
		BitVectorIter {
			data: &self.data,
			block_i: 0,
			k: 0
		}
	}
}
impl Vector<usize, El<Fp<2>>, Fp<2>> for BitVector {
	fn ring(&self) -> &Fp<2> { &Fp::<2>::RING }
	fn set(&mut self, i: usize, coef: El<Fp<2>>) {
		let (j, k) = (i / 64, i % 64);
		if Fp::<2>::RING.is_one(&coef) {
			if j >= self.data.len() {
				self.data.resize_with(j + 1, || { 0 });
			}
			self.data[j] |= 1 << k;
		} else {
			if j < self.data.len() {
				self.data[j] &= !(1 << k);
				self.reduce();
			}
		}
	}
	fn get(&self, i: &usize) -> Option<&El<Fp<2>>> {
		let (j, k) = (i / 64, i % 64);
		if j >= self.data.len() {
			return None;
		}
		if (self.data[j] >> k) & 1 == 1 {
			Some(&ONE)
		} else {
			Some(&ZERO)
		}
	}
	fn clear(&mut self) {
		self.data.clear();
	}
	fn add(&mut self, i: usize, coef: El<Fp<2>>) {
		if Fp::<2>::RING.is_zero(&coef) { return; }
		let (j, k) = (i / 64, i % 64);
		if j >= self.data.len() {
			self.data.resize_with(j + 1, || { 0 });
		}
		self.data[j] ^= 1 << k;
		self.reduce();
	}
	#[inline(always)]
	fn sub(&mut self, i: usize, coef: El<Fp<2>>) {
		self.add(i, coef);
	}
	fn add_assign(&mut self, rhs: &Self) {
		if rhs.data.len() > self.data.len() {
			self.data.resize_with(rhs.data.len(), || { 0 });
		}
		for j in 0..rhs.data.len() {
			self.data[j] ^= rhs.data[j];
		}
		self.reduce();
	}
	#[inline(always)]
	fn sub_assign(&mut self, rhs: &Self) {
		Vector::add_assign(self, rhs);
	}
	fn add_assign_mul(&mut self, rhs: &Self, mul: &El<Fp<2>>) {
		if Fp::<2>::RING.is_one(mul) {
			Vector::add_assign(self, rhs);
		}
	}
	#[inline(always)]
	fn sub_assign_mul(&mut self, rhs: &Self, mul: &El<Fp<2>>) {
		self.add_assign_mul(rhs, mul);
	}
	#[inline(always)]
	fn mul_assign_general(&mut self, mul: &El<Fp<2>>) {
		self.mul_assign(mul);
	}
	fn mul_assign(&mut self, mul: &El<Fp<2>>) {
		if Fp::<2>::RING.is_zero(&mul) {
			self.clear();
		}
	}
	fn div_assign(&mut self, div: &El<Fp<2>>) {
		assert!(Fp::<2>::RING.is_one(div), "division by zero");
	}
	fn dot(&self, rhs: &Self) -> El<Fp<2>> {
		let mut block = 0;
		for (b1, b2) in self.data.iter().zip(rhs.data.iter()) {
			block ^= b1 & b2;
		}
		let ones = block.count_ones() as i32 % 2;
		Fp::<2>::RING.int_hom().map(ones)
	}
	fn dot_in<R2: RingBase + ?Sized, H: Homomorphism<<Fp::<2> as RingStore>::Type, R2>>(&self, hom: H, rhs: &Self) -> R2::Element {
		let mut dot = 0;
		for (b1, b2) in self.data.iter().zip(rhs.data.iter()) {
			dot += (b1 & b2).count_ones() as i32;
		}
		hom.codomain().int_hom().map(dot)
	}
}
impl BitVector {
	pub fn new() -> Self {
		Self::default()
	}
	pub fn one(i: usize) -> Self {
		let (j, k) = (i / 64, i % 64);
		let mut data = vec![0; j + 1];
		data[j] |= 1 << k;
		Self { data }
	}
	// preserves invariant: the highest block is not zero
	#[inline(always)]
	fn reduce(&mut self) {
		let mut n = self.data.len();
		while n > 0 {
			if self.data[n - 1] != 0 { break; }
			self.data.pop();
			n -= 1;
		}
	}

	pub fn add_block(&mut self, i: usize, block: u64) {
		if i >= self.data.len() {
			self.data.resize_with(i + 1, || { 0 });
		}
		self.data[i] ^= block;
		self.reduce();
	}
}
