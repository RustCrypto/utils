use crate::rng::{PrivateRng, PublicRng};
use checkct_macros::checkct;
use core::hint::black_box;
use ctutils::{Choice, CtSelect};

macro_rules! private_integer {
    ($ty:ty) => {{
        let mut bytes = [0u8; size_of::<$ty>()];
        PrivateRng.fill_bytes(&mut bytes);
        <$ty>::from_le_bytes(bytes)
    }};
}

mod comparisons;
mod composition;
mod negation;
mod nonzero;
mod predicates;
mod primitives;

macro_rules! scalar_checks {
    ($module:ident, $ty:ty, $from_lsb:ident, $from_lt:ident, $select:ident) => {
        mod $module {
            use super::*;

            ctverify::check! {
                pub fn choice_select(secret a: $ty, secret b: $ty, secret condition: $ty) -> $ty {
                    select(a, b, condition)
                }

                /// Keep the comparison and selection together to test their optimization.
                /// Selecting the minimum avoids native arithmetic unrelated to ctutils.
                pub fn choice_select_after_lt(secret a: $ty, secret b: $ty) -> $ty {
                    select_min(a, b)
                }

                /// Compare the const helper with the cmov-backed trait on the same expression.
                pub fn ct_select_after_choice_lt(secret a: $ty, secret b: $ty) -> $ty {
                    select_min_with_ct_select(a, b)
                }
            }

            #[inline(never)]
            fn select(a: $ty, b: $ty, condition: $ty) -> $ty {
                Choice::$from_lsb(condition).$select(a, b)
            }

            #[inline(never)]
            fn select_min(a: $ty, b: $ty) -> $ty {
                let choice = Choice::$from_lt(a, b);
                choice.$select(b, a)
            }

            #[inline(never)]
            fn select_min_with_ct_select(a: $ty, b: $ty) -> $ty {
                let choice = Choice::$from_lt(a, b);
                b.ct_select(&a, choice)
            }
        }
    };
}

scalar_checks!(u8_ops, u8, from_u8_lsb, from_u8_lt, select_u8);
scalar_checks!(u16_ops, u16, from_u16_lsb, from_u16_lt, select_u16);
scalar_checks!(u32_ops, u32, from_u32_lsb, from_u32_lt, select_u32);
scalar_checks!(u64_ops, u64, from_u64_lsb, from_u64_lt, select_u64);
scalar_checks!(u128_ops, u128, from_u128_lsb, from_u128_lt, select_u128);

mod u128_comparisons {
    use super::*;
    use ctutils::{CtGt, CtLt};

    ctverify::check! {
        pub fn choice_lt(secret a: u128, secret b: u128) -> u8 {
            Choice::from_u128_lt(a, b).to_u8()
        }

        pub fn choice_le(secret a: u128, secret b: u128) -> u8 {
            Choice::from_u128_le(a, b).to_u8()
        }

        pub fn ct_lt(secret a: u128, secret b: u128) -> u8 {
            a.ct_lt(&b).to_u8()
        }

        pub fn ct_gt(secret a: u128, secret b: u128) -> u8 {
            a.ct_gt(&b).to_u8()
        }
    }
}
