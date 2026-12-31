use crate::*;

use std::cmp::Ordering;
use std::fmt::Display;
use std::ops::*;

use itertools::*;

#[derive(Clone, PartialEq, Eq, Debug, Hash)]
pub struct Permutation {
	pub data: Vec<usize>
}
impl Display for Permutation {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{:?}", self.data)
	}
}
impl PartialOrd for Permutation {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}
impl Ord for Permutation {
	fn cmp(&self, other: &Self) -> Ordering {
		match usize::cmp(&self.data.len(), &other.data.len()) {
			Ordering::Equal => {
				Vec::cmp(&self.data, &other.data)
			}
			x => { x }
		}
	}
}
impl From<Vec<usize>> for Permutation {
	fn from(data: Vec<usize>) -> Self {
		Self { data }
	}
}
impl Index<usize> for Permutation {
	type Output = usize;
	#[inline(always)]
	fn index(&self, index: usize) -> &Self::Output {
		&self.data[index]
	}
}
impl IndexMut<usize> for Permutation {
	#[inline(always)]
	fn index_mut(&mut self, index: usize) -> &mut Self::Output {
		&mut self.data[index]
	}
}
impl Mul for &Permutation {
	type Output = Permutation;
	fn mul(self, rhs: &Permutation) -> Self::Output {
		debug_assert_eq!(self.degree(), rhs.degree(), "cannot multiply permutations of sizes {} and {}", self.degree(), rhs.degree());
		let n = self.degree();
		let mut data = Vec::with_capacity(n);
		for i in 0..n {
			data.push(self[rhs[i]]);
		}
		Permutation { data }
	}
}
impl Mul<Permutation> for &Permutation {
	type Output = Permutation;
	#[inline(always)]
	fn mul(self, rhs: Permutation) -> Self::Output {
		self * &rhs
	}
}
impl Mul for Permutation {
	type Output = Permutation;
	#[inline(always)]
	fn mul(self, rhs: Permutation) -> Self::Output {
		&self * &rhs
	}
}
impl Mul<&Permutation> for Permutation {
	type Output = Permutation;
	#[inline(always)]
	fn mul(self, rhs: &Permutation) -> Self::Output {
		&self * rhs
	}
}
impl MulAssign<&Permutation> for Permutation {
	fn mul_assign(&mut self, rhs: &Permutation) {
		debug_assert_eq!(self.degree(), rhs.degree(), "cannot multiply permutations of sizes {} and {}", self.degree(), rhs.degree());
		let n = self.degree();
		let mut data = Vec::with_capacity(n);
		for i in 0..n {
			data.push(self[rhs[i]]);
		}
		self.data = data;
	}
}
impl MulAssign<Permutation> for Permutation {
	#[inline(always)]
	fn mul_assign(&mut self, rhs: Permutation) {
		*self *= &rhs;
	}
}
impl Div for &Permutation {
	type Output = Permutation;
	fn div(self, rhs: &Permutation) -> Self::Output {
		debug_assert_eq!(self.degree(), rhs.degree(), "cannot divide permutations of sizes {} and {}", self.degree(), rhs.degree());
		let n = self.degree();
		let mut data = vec![0; n];
		for i in 0..n {
			data[rhs[i]] = self[i];
		}
		Permutation { data }
	}
}
impl Div<Permutation> for &Permutation {
	type Output = Permutation;
	#[inline(always)]
	fn div(self, rhs: Permutation) -> Self::Output {
		self / &rhs
	}
}
impl Div for Permutation {
	type Output = Permutation;
	#[inline(always)]
	fn div(self, rhs: Permutation) -> Self::Output {
		&self / &rhs
	}
}
impl Div<&Permutation> for Permutation {
	type Output = Permutation;
	#[inline(always)]
	fn div(self, rhs: &Permutation) -> Self::Output {
		&self / rhs
	}
}
impl DivAssign<&Permutation> for Permutation {
	fn div_assign(&mut self, rhs: &Permutation) {
		debug_assert_eq!(self.degree(), rhs.degree(), "cannot divide permutations of sizes {} and {}", self.degree(), rhs.degree());
		let n = self.degree();
		let mut data = vec![0; n];
		for i in 0..n {
			data[rhs[i]] = self[i];
		}
		self.data = data;
	}
}
impl DivAssign<Permutation> for Permutation {
	#[inline(always)]
	fn div_assign(&mut self, rhs: Permutation) {
		*self /= &rhs;
	}
}
impl CombGrad for Permutation {
	#[inline(always)]
	fn degree(&self) -> usize {
		self.data.len()
	}
}
impl CombEnum<usize> for Permutation {
	type Iter = itertools::structs::MapInto<itertools::Permutations<std::ops::Range<usize>>, Permutation>;
	fn iterate_deg_inner(degree: usize) -> Self::Iter {
		(0..degree).permutations(degree).map_into()
	}
	fn count_deg(degree: usize) -> Option<usize> {
		Some((2..=degree).product())
	}
}
impl Permutation {
	/// Create with an explicit mapping.
	pub fn new(n: usize, f: impl Fn(usize) -> usize) -> Self {
		let mut data = vec![0; n];
		for i in 0..n {
			data[i] = f(i);
		}
		let pi = Self { data };
		pi.validate();
		pi
	}
	/// The identity transposition.
	pub fn id(n: usize) -> Self {
		let mut data = vec![0; n];
		for i in 0..n {
			data[i] = i;
		}
		Self { data }
	}
	/// The `(i i+1)` transposition.
	pub fn t(n: usize, i: usize) -> Self {
		assert!(i + 1 < n, "transposition ({} {}) out of bounds on {} elements", i, i + 1, n);
		let mut data = vec![0; n];
		for j in 0..n {
			data[j] = match j {
				j if j == i => { i + 1 }
				j if j == i + 1 => { i }
				_ => { j }
			};
		}
		Self { data }
	}
	pub fn validate(&self) {
		let n = self.degree();
		let mut data = self.data.clone();
		data.sort_unstable();
		for i in 0..n {
			assert!(i == data[i], "invalid permutation {self}");
		}
	}
	pub fn is_id(&self) -> bool {
		self.data.iter().enumerate().all(|(i, &a)| i == a)
	}
	pub fn mul_assign_buf(&mut self, rhs: &Permutation, buf: &mut [usize]) {
		debug_assert_eq!(self.degree(), rhs.degree(), "cannot multiply permutations of sizes {} and {}", self.degree(), rhs.degree());
		let n = self.degree();
		for i in 0..n {
			buf[i] = self[rhs[i]];
		}
		self.data.copy_from_slice(buf);
	}
	pub fn inv(&self) -> Self {
		let n = self.degree();
		let mut data = vec![0; n];
		for i in 0..n {
			data[self[i]] = i;
		}
		Self { data }
	}
	/// Reassigns an element, moving intermediate elements accordingly.
	pub fn reassign(&mut self, k: usize, v: usize) {
		let n = self.degree();
		let v0 = self[k];
		if v > v0 {
			for i in 0..n {
				if (v0 + 1..=v).contains(&self[i]) {
					self[i] -= 1;
				}
			}
			self[k] = v;
		} else if v < v0 {
			for i in 0..n {
				if (v..v0).contains(&self[i]) {
					self[i] += 1;
				}
			}
			self[k] = v;
		}
	}
	/// Inserts the `k->v` mapping; changes indices of larger elements.
	pub fn insert(&mut self, k: usize, v: usize) {
		let n = self.degree();
		for i in 0..n {
			if self[i] >= v {
				self[i] += 1;
			}
		}
		self.data.insert(k, v);
	}
	/// Removes the image of `k` and returns its value.
	pub fn remove(&mut self, k: usize) -> usize {
		let n = self.degree();
		let v = self.data.remove(k);
		for i in 0..n - 1 {
			if self[i] > v {
				self[i] -= 1;
			}
		}
		v
	}
	pub fn lehmer(&self) -> Vec<usize> {
		let n = self.degree();
		(0..n).map(|i| {
			(i + 1..n)
				.filter(|&j| self[j] < self[i])
				.count()
		}).collect()
	}
	pub fn index(&self) -> usize {
		let n = self.degree();
		(0..n).map(|i| {
			let k = (i + 1..n)
				.filter(|&j| self[j] < self[i])
				.count();
			k * factorial(n - 1 - i)
		}).sum()
	}
}

const FACTORIAL: &[usize] = &[
	1,
	1,
	2,
	6,
	24,
	120,
	720,
	5040,
	40320,
	362880,
	3628800,
	39916800,
	479001600,
	6227020800,
	87178291200,
	1307674368000,
	20922789888000,
	355687428096000,
	6402373705728000,
	121645100408832000,
	2432902008176640000
];
fn factorial(n: usize) -> usize {
	if n < FACTORIAL.len() {
		FACTORIAL[n]
	} else {
		panic!("factorial({n}): usize overflow");
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn index_consistent() {
		for n in 0..=10 {
			for (i, pi) in Permutation::iterate_deg_inner(n).enumerate() {
				assert_eq!(pi.index(), i);
			}
		}
	}
}
