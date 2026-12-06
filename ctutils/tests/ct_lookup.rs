//! Lookup boundaries and custom index implementations.

use core::ops::AddAssign;
use ctutils::{Choice, CtEq, CtIndex, CtLookup};

#[test]
fn u8_boundaries() {
    let table: [u8; 256] = core::array::from_fn(|i| u8::try_from(i).unwrap());
    assert_eq!(table.ct_lookup(u8::MAX).into_option(), Some(u8::MAX));
    assert_eq!([0u8; 0].ct_lookup(0u8).into_option(), None);

    for len in [0, 1, 255, 256] {
        let slice = &table[..len];
        for index in 0..=u8::MAX {
            assert_eq!(
                slice.ct_lookup(index).into_option(),
                slice.get(usize::from(index)).copied(),
                "length {len}, index {index}",
            );
        }
    }
}

#[test]
fn i8_boundaries() {
    let table: [u8; 128] = core::array::from_fn(|i| u8::try_from(i).unwrap());
    for index in i8::MIN..=i8::MAX {
        assert_eq!(
            table.ct_lookup(index).into_option(),
            usize::try_from(index)
                .ok()
                .and_then(|i| table.get(i).copied()),
        );
    }
}

#[test]
#[should_panic(expected = "slice exceeds index range")]
fn oversized_u8_slice() {
    let _ = [0u8; 257].as_slice().ct_lookup(0u8);
}

#[test]
#[should_panic(expected = "slice exceeds index range")]
fn oversized_i8_slice() {
    let _ = [0u8; 129].as_slice().ct_lookup(-1i8);
}

#[test]
fn wide_indices() {
    // Signed types wider than `usize` also support its full range.
    assert_eq!(<u128 as CtIndex>::MAX, usize::MAX);
    assert_eq!(<i128 as CtIndex>::MAX, usize::MAX);

    let table = [1u8, 2, 3];
    assert_eq!(table.ct_lookup(2u128).into_option(), Some(3));
    assert_eq!(table.ct_lookup(u128::MAX).into_option(), None);
    assert_eq!(table.ct_lookup(i128::MIN).into_option(), None);
    assert_eq!(table.ct_lookup(i128::MAX).into_option(), None);
}

#[test]
fn custom_index() {
    // Neither `Copy` nor `From<u8>` is required.
    #[derive(Default)]
    struct Index(u8);

    impl AddAssign for Index {
        fn add_assign(&mut self, rhs: Self) {
            self.0 += rhs.0;
        }
    }

    impl CtEq for Index {
        fn ct_eq(&self, other: &Self) -> Choice {
            self.0.ct_eq(&other.0)
        }
    }

    impl CtIndex for Index {
        const ONE: Self = Self(1);
        const MAX: usize = 255;
    }

    let table: [u8; 256] = core::array::from_fn(|i| u8::try_from(i).unwrap());
    assert_eq!(table.ct_lookup(Index(255)).into_option(), Some(255));
    assert_eq!(table[..255].ct_lookup(Index(255)).into_option(), None);
}
