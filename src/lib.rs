#![cfg_attr(docsrs, feature(doc_cfg))]

#![allow(clippy::needless_range_loop)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::manual_is_multiple_of)]

use std::hash::Hasher;
use std::ops::Deref;

#[cfg_attr(docsrs, doc(cfg(feature = "rayon")))]
#[cfg(feature = "rayon")]
pub use rayon;
#[cfg_attr(docsrs, doc(cfg(feature = "petgraph")))]
#[cfg(feature = "petgraph")]
pub use petgraph;
#[cfg(feature = "feanor-math")]
pub use feanor_math;

// modules

mod util;
pub(crate) use util::*;

pub mod collections {
	pub mod map;
	pub mod set;
	pub mod index;
}

pub mod objects {
	pub mod chord_diagram;
	pub mod permutation;
	#[cfg(feature = "petgraph")]
	pub mod graph;
	#[cfg(feature = "petgraph")]
	pub mod multigraph;
	#[cfg(feature = "petgraph")]
	pub mod cyclic_order;
	#[cfg(feature = "petgraph")]
	pub mod embedded_graph;
	#[cfg(feature = "petgraph")]
	pub mod intersection_graph;
	#[cfg(feature = "petgraph")]
	pub mod framed_graph;
	#[cfg(feature = "petgraph")]
	pub mod graph_template;
}

#[cfg(feature = "feanor-math")]
pub mod linalg {
	mod vector;
	pub use vector::*;
	mod btree_vector;
	pub use btree_vector::*;
	mod bit_vector;
	pub use bit_vector::*;
	mod sparse_vector;
	pub use sparse_vector::*;
}

pub mod io {
	mod csv;
	pub use csv::*;
}

// core traits

pub trait CombEq<G = Self> {
	type Certificate;
	fn hash(&self, hasher: &mut impl Hasher);
	fn is_isomorphic(&self, other: &G) -> bool;
	fn find_isomorphism(&self, other: &G) -> Option<Self::Certificate>;
}
impl<T: Deref> CombEq for T where T::Target: CombEq + Sized {
	type Certificate = <T::Target as CombEq>::Certificate;
	fn hash(&self, hasher: &mut impl Hasher) {
		self.deref().hash(hasher);
	}
	fn is_isomorphic(&self, other: &Self) -> bool {
		self.deref().is_isomorphic(other.deref())
	}
	fn find_isomorphism(&self, other: &Self) -> Option<Self::Certificate> {
		self.deref().find_isomorphism(other.deref())
	}
}

pub trait CombGrad<T: Copy + Eq + Send + Sync = usize> {
	fn degree(&self) -> T;
}

pub trait CombEnum<T: Copy + Eq + Send + Sync>: CombGrad<T> {
	type Iter: Iterator<Item=Self>;
	fn iterate_deg_inner(degree: T) -> Self::Iter;

	fn iterate_deg(degree: T) -> SizedIter<Self::Iter> {
		SizedIter {
			iter: Self::iterate_deg_inner(degree),
			n_remaining: Self::count_deg(degree)
		}
	}
	fn collect_deg(degree: T) -> Vec<Self> where Self: Sized {
		Self::iterate_deg_inner(degree).collect()
	}
	fn count_deg(degree: T) -> Option<usize> {
		Self::iterate_deg_inner(degree).size_hint().1
	}
}

pub trait CombCan: Sized + Eq {
	type Input;
	#[allow(unused_variables)]
	#[inline]
	fn validate(input: &Self::Input) -> bool { true }
	fn canonicalise(input: &mut Self::Input);
	unsafe fn from_raw(input: Self::Input) -> Self;

	fn new_unchecked(input: Self::Input) -> Self {
		assert!(Self::validate(&input));
		unsafe { Self::from_raw(input) }
	}
	fn new(mut input: Self::Input) -> Self {
		assert!(Self::validate(&input));
		Self::canonicalise(&mut input);
		unsafe { Self::from_raw(input) }
	}
}
