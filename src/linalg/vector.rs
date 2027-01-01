use feanor_math::divisibility::Domain;
use feanor_math::field::Field;
use feanor_math::field::FieldStore;
use feanor_math::homomorphism::*;
use feanor_math::ring::*;

/// A vector type with coefficients in `T`, indexed by `I`.
pub trait Vector<I, T, R=()> {
	fn ring(&self) -> &R;
	/// Sets the coefficient corresponding to `k`.
	fn set(&mut self, k: I, coef: T);
	/// Returns the stored coefficient if there is any.
	fn get(&self, k: &I) -> Option<&T>;
	/// Sets the vector to zero.
	fn clear(&mut self);
	/// Adds `v` to the coefficient corresponding to `k`.
	fn add(&mut self, k: I, coef: T);
	/// Subtracts `v` from the coefficient corresponding to `k`.
	fn sub(&mut self, k: I, coef: T);
	/// Adds `rhs` to self.
	fn add_assign(&mut self, rhs: &Self);
	/// Subtracts `rhs` from self.
	fn sub_assign(&mut self, rhs: &Self);
	/// Adds `rhs` to self with multiplier `mul`.
	fn add_assign_mul(&mut self, rhs: &Self, mul: &T);
	/// Subtracts `rhs` from self with multiplier `mul`.
	fn sub_assign_mul(&mut self, rhs: &Self, mul: &T);
	/// Multiplies self by `mul` (possible zero divisors).
	fn mul_assign_general(&mut self, mul: &T);
	/// Multiplies self by `mul` (no zero divisors).
	fn mul_assign(&mut self, mul: &El<R>) where R: RingStore, R::Type: Domain;
	/// Divides self by `div`.
	/// Panics if `div` is zero.
	fn div_assign(&mut self, div: &El<R>) where R: RingStore, R::Type: Field {
		let mul = self.ring().div(&self.ring().one(), div);
		self.mul_assign(&mul);
	}
	/// Scalar product.
	fn dot(&self, rhs: &Self) -> T;
	/// Scalar product in another ring `R2`.
	fn dot_in<R2: RingBase + ?Sized, H: Homomorphism<R::Type, R2>>(&self, hom: H, rhs: &Self) -> R2::Element where R: RingStore;
	/// Scalar product in another ring `R2` through a canonical homomorphism.
	fn dot_in_can<R2: RingStore>(&self, ring: R2, rhs: &Self) -> El<R2> where R: RingStore, R2::Type: CanHomFrom<R::Type> {
		let hom = ring.can_hom(self.ring()).unwrap();
		self.dot_in(hom, rhs)
	}

	fn iter<'a>(&'a self) -> <&'a Self as IntoIterator>::IntoIter where &'a Self: IntoIterator {
		self.into_iter()
	}

	/// A parallel version of `add_assign`.
	fn par_add_assign(&mut self, rhs: &Self) where I: Sync, T: Sync + Send, R: Sync {
		self.add_assign(rhs);
	}
	/// A parallel version of `sub_assign`.
	fn par_sub_assign(&mut self, rhs: &Self) where I: Sync, T: Sync + Send, R: Sync {
		self.sub_assign(rhs);
	}
	/// A parallel version of `add_assign_mul`.
	fn par_add_assign_mul(&mut self, rhs: &Self, mul: &T) where I: Sync, T: Sync + Send, R: Sync {
		self.add_assign_mul(rhs, mul);
	}
	/// A parallel version of `sub_assign_mul`.
	fn par_sub_assign_mul(&mut self, rhs: &Self, mul: &T) where I: Sync, T: Sync + Send, R: Sync {
		self.sub_assign_mul(rhs, mul);
	}
	/// A parallel version of `mul_assign_general`.
	fn par_mul_assign_general(&mut self, mul: &T) where I: Sync, T: Sync + Send, R: Sync {
		self.mul_assign_general(mul);
	}
	/// A parallel version of `mul_assign`.
	fn par_mul_assign(&mut self, mul: &El<R>) where I: Sync, T: Sync + Send, R: RingStore + Sync, R::Type: Domain {
		self.mul_assign(mul);
	}
	/// A parallel version of `dot`.
	fn par_dot(&self, rhs: &Self) -> T where I: Sync, T: Sync + Send, R: Sync {
		self.dot(rhs)
	}
	/// A parallel version of `dot_in`.
	fn par_dot_in<
		R2: RingBase + ?Sized,
		H: Homomorphism<R::Type, R2>
	>(&self, hom: H, rhs: &Self) -> R2::Element where
		I: Sync,
		T: Sync + Send,
		R: Sync + RingStore,
		H: Sync,
		H::CodomainStore: Sync,
		R2::Element: Sync + Send
	{
		self.dot_in(hom, rhs)
	}
	/// A parallel version of `dot_in_can`.
	fn par_dot_in_can<
		R2: Sync + RingStore
	>(&self, ring: R2, rhs: &Self) -> El<R2> where
		I: Sync,
		T: Sync + Send,
		R: Sync + RingStore,
		R2::Type: CanHomFrom<R::Type>,
		<R2::Type as CanHomFrom<R::Type>>::Homomorphism: Sync,
		El<R2>: Sync + Send
	{
		let hom = ring.can_hom(self.ring()).unwrap();
		self.par_dot_in(hom, rhs)
	}
}
