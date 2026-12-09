use crate::CtEq;
use core::ops::AddAssign;

/// Index type for constant-time table lookups using [`CtLookup`](crate::CtLookup).
///
/// Implementations must have a [`Default`] value representing zero. Repeatedly adding [`ONE`]
/// must produce successive indices up to and including [`MAX`], without wrapping or panicking.
/// Equality comparisons must follow the constant-time requirements of [`CtEq`].
///
/// This trait is implemented for all primitive integer types and may also be implemented for
/// custom index types. Negative signed indices never match an entry.
///
/// [`ONE`]: Self::ONE
/// [`MAX`]: Self::MAX
pub trait CtIndex: CtEq + Default + AddAssign {
    /// Value representing one, used to advance to the next index.
    const ONE: Self;

    /// Largest representable nonnegative index, capped at [`usize::MAX`].
    const MAX: usize;
}

macro_rules! impl_ct_index {
    ( $($ty:ty),+ ) => {
        $(
            impl CtIndex for $ty {
                const ONE: Self = 1;

                // All maxima are nonnegative and fit in `u128`. Only narrow after clamping.
                #[allow(
                    trivial_numeric_casts,
                    clippy::cast_lossless,
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss
                )]
                const MAX: usize = if <$ty>::MAX as u128 > usize::MAX as u128 {
                    usize::MAX
                } else {
                    <$ty>::MAX as usize
                };
            }
        )+
    };
}

impl_ct_index!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);
