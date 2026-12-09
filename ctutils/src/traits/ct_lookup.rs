use crate::{CtAssign, CtIndex, CtOption};

#[cfg(doc)]
use core::ops::Index;

/// Constant-time lookup by index, similar to the [`Index`] trait, but returning an owned result in
/// constant-time.
///
/// The implementations for arrays, slices, and their allocated counterparts require [`CtIndex`].
/// Every entry must be addressable by the index type: a `u8` index supports up to 256 entries.
/// For arrays, this is checked at compile time when `ct_lookup` is instantiated. For slices,
/// `Vec`, and `Box<[T]>`, this is checked at runtime.
pub trait CtLookup<Idx> {
    /// Output type returned by the lookup operation.
    type Output: CtAssign;

    /// Attempt to retrieve the item at the given `index`, either returning it or the [`CtOption`]
    /// equivalent of [`None`] if the `index` was out-of-bounds.
    ///
    /// # Panics
    ///
    /// The implementations for slices and their allocated counterparts panic if the last entry's
    /// index exceeds [`Idx::MAX`](CtIndex::MAX). This check depends only on the public table length
    /// and index type, not on the supplied `index`.
    #[must_use]
    fn ct_lookup(&self, index: Idx) -> CtOption<Self::Output>;
}

impl<T, Idx> CtLookup<Idx> for [T]
where
    T: CtAssign + Default,
    Idx: CtIndex,
{
    type Output = T;

    #[inline]
    #[track_caller]
    #[allow(clippy::arithmetic_side_effects)]
    fn ct_lookup(&self, index: Idx) -> CtOption<T> {
        assert!(
            self.len().saturating_sub(1) <= Idx::MAX,
            "slice exceeds index range",
        );

        let mut ret = CtOption::none();
        let mut i = Idx::default();

        for (offset, item) in self.iter().enumerate() {
            // Increment only between entries so a full-range table cannot overflow.
            if offset != 0 {
                i += Idx::ONE;
            }

            ret.insert_if(item, i.ct_eq(&index));
        }

        ret
    }
}

impl<T, Idx, const N: usize> CtLookup<Idx> for [T; N]
where
    T: CtAssign + Default,
    Idx: CtIndex,
{
    type Output = T;

    #[inline]
    fn ct_lookup(&self, index: Idx) -> CtOption<T> {
        const {
            assert!(N == 0 || N - 1 <= Idx::MAX, "array exceeds index range");
        }

        self.as_slice().ct_lookup(index)
    }
}

#[cfg(feature = "alloc")]
mod alloc {
    use super::{CtAssign, CtIndex, CtLookup, CtOption};
    use ::alloc::{boxed::Box, vec::Vec};

    impl<T, Idx> CtLookup<Idx> for Box<[T]>
    where
        T: CtAssign + Default,
        Idx: CtIndex,
    {
        type Output = T;

        #[inline]
        #[track_caller]
        fn ct_lookup(&self, index: Idx) -> CtOption<T> {
            (**self).ct_lookup(index)
        }
    }

    impl<T, Idx> CtLookup<Idx> for Vec<T>
    where
        T: CtAssign + Default,
        Idx: CtIndex,
    {
        type Output = T;

        #[inline]
        #[track_caller]
        fn ct_lookup(&self, index: Idx) -> CtOption<T> {
            self.as_slice().ct_lookup(index)
        }
    }
}

#[cfg(test)]
mod tests {
    mod array {
        use crate::CtLookup;

        const EXAMPLE: [u8; 3] = [1, 2, 3];

        #[test]
        fn ct_lookup_u32() {
            assert_eq!(EXAMPLE.ct_lookup(0u32).unwrap(), 1);
            assert_eq!(EXAMPLE.ct_lookup(1u32).unwrap(), 2);
            assert_eq!(EXAMPLE.ct_lookup(2u32).unwrap(), 3);
            assert!(EXAMPLE.ct_lookup(3u32).is_none().to_bool());
            assert!(EXAMPLE.ct_lookup(4u32).is_none().to_bool());
        }

        #[test]
        fn ct_lookup_usize() {
            assert_eq!(EXAMPLE.ct_lookup(0usize).unwrap(), 1);
            assert_eq!(EXAMPLE.ct_lookup(1usize).unwrap(), 2);
            assert_eq!(EXAMPLE.ct_lookup(2usize).unwrap(), 3);
            assert!(EXAMPLE.ct_lookup(3usize).is_none().to_bool());
            assert!(EXAMPLE.ct_lookup(4usize).is_none().to_bool());
        }
    }

    mod slice {
        use crate::CtLookup;

        const EXAMPLE: &[u8] = &[1, 2, 3];

        #[test]
        fn ct_lookup_u32() {
            assert_eq!(EXAMPLE.ct_lookup(0u32).unwrap(), 1);
            assert_eq!(EXAMPLE.ct_lookup(1u32).unwrap(), 2);
            assert_eq!(EXAMPLE.ct_lookup(2u32).unwrap(), 3);
            assert!(EXAMPLE.ct_lookup(3u32).is_none().to_bool());
            assert!(EXAMPLE.ct_lookup(4u32).is_none().to_bool());
        }

        #[test]
        fn ct_lookup_usize() {
            assert_eq!(EXAMPLE.ct_lookup(0usize).unwrap(), 1);
            assert_eq!(EXAMPLE.ct_lookup(1usize).unwrap(), 2);
            assert_eq!(EXAMPLE.ct_lookup(2usize).unwrap(), 3);
            assert!(EXAMPLE.ct_lookup(3usize).is_none().to_bool());
            assert!(EXAMPLE.ct_lookup(4usize).is_none().to_bool());
        }
    }
}
