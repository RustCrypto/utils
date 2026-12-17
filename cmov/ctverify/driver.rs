//! Constant-time checks for the u32 and u64 primitives.

use cmov::{Cmov, CmovEq};

macro_rules! scalar_checks {
    ($module:ident, $ty:ty) => {
        mod $module {
            use super::*;

            ctverify::check! {
                pub fn cmovnz(secret a: $ty, secret b: $ty, secret cond: u8) -> $ty {
                    let mut out = a;
                    out.cmovnz(&b, cond);
                    out
                }

                pub fn cmovz(secret a: $ty, secret b: $ty, secret cond: u8) -> $ty {
                    let mut out = a;
                    out.cmovz(&b, cond);
                    out
                }

                pub fn cmoveq(secret a: $ty, secret b: $ty, secret init: u8, secret cond: u8) -> u8 {
                    let mut out = init;
                    a.cmoveq(&b, cond, &mut out);
                    out
                }

                pub fn cmovne(secret a: $ty, secret b: $ty, secret init: u8, secret cond: u8) -> u8 {
                    let mut out = init;
                    a.cmovne(&b, cond, &mut out);
                    out
                }
            }
        }
    };
}

scalar_checks!(u32_ops, u32);
scalar_checks!(u64_ops, u64);
