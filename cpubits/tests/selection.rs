//! Check the selectors from outside the defining crate.

use cpubits::{CPUBITS, cpubits, define_macro};

cpubits! { 16 => { type Word = u16; } }
cpubits! { 32 => { type Word = u32; } }
cpubits! { 64 => { type Word = u64; } }

// CI also compiles this test with an override applied to this crate alone.
// Re-evaluating the caller's cfgs would make Word disagree with CPUBITS.
const _: () = assert!(Word::BITS == CPUBITS);

#[test]
fn grouped_arms() {
    cpubits! {
        16 | 32 => { type AtLeast32 = u32; }
        64 => { type AtLeast32 = u64; }
    }

    let at_most_32 = cpubits! {
        16 => { 16 }
        32 | 64 => { 32 }
    };

    assert_eq!(AtLeast32::BITS, CPUBITS.max(32));
    assert_eq!(at_most_32, CPUBITS.min(32));
}

#[test]
fn statement_scope() {
    cpubits! { 16 => { let small = true; } }
    cpubits! { 32 | 64 => { let small = false; } }
    cpubits! { 16 | 32 => { let large = false; } }
    cpubits! { 64 => { let large = true; } }

    assert_eq!(small, CPUBITS == 16);
    assert_eq!(large, CPUBITS == 64);
}

mod layout {
    // Exercise each predicate separately in CI on Wasm and 32-bit x86.
    cpubits::define_macro! {
        word_bits {
            target_arch = "wasm32",
            target_arch = "x86",
        }
    }
    pub(crate) use word_bits as bits;

    word_bits! {
        16 => { pub type Word = u16; }
        32 => { pub type Word = u32; }
        64 => { pub type Word = u64; }
    }
}

#[test]
fn independent_profiles() {
    define_macro! { native {} }

    native! {
        16 => { type Native = u16; }
        32 => { type Native = u32; }
        64 => { type Native = u64; }
    }

    layout::bits! {
        16 => { type Imported = u16; }
        32 => { type Imported = u32; }
        64 => { type Imported = u64; }
    }

    let _: Imported = layout::Word::MAX;

    let expected = cfg_select! {
        cpubits = "16" => (16, 16),
        cpubits = "32" => (32, 32),
        cpubits = "64" => (64, 64),
        any(target_arch = "wasm32", target_arch = "x86") => (32, 64),
        _ => (usize::BITS, usize::BITS),
    };
    assert_eq!((Native::BITS, Imported::BITS), expected);
}
