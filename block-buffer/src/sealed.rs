use hybrid_array::{
    sizes::{U0, U1, U256},
    typenum::{IsLess, NonZero, True},
};

use super::{Array, ArraySize};
use core::{mem::MaybeUninit, ptr};

type Block<N> = MaybeUninit<Array<u8, N>>;

/// Sealed trait for buffer kinds.
///
/// Note that users may access the trait methods through the `BufferKind` trait:
/// ```
/// use block_buffer::{Eager, BufferKind, array::typenum::U8};
///
/// fn use_sealed_methods<T: BufferKind>() {
///     let mut buf = core::mem::MaybeUninit::uninit();
///     let mut pos = Default::default();
///     T::set_pos::<U8>(&mut buf, &mut pos, 4);
///     let res = unsafe { T::get_pos::<U8>(&buf, &mut pos) };
///     assert_eq!(res, 4);
///     assert!(T::invariant(4, 8));
///     assert!(!T::invariant(10, 8));
/// }
///
/// use_sealed_methods::<block_buffer::Eager>();
/// use_sealed_methods::<block_buffer::Lazy>();
/// ```
///
/// This is why `set_pos` and `get_pos` are bounded on [`BlockSizes`]:
/// ```compile_fail
/// use block_buffer::{Eager, BufferKind, array::typenum::U0};
///
/// fn f<T: BufferKind>() {
///     let mut buf = core::mem::MaybeUninit::uninit();
///     T::set_pos::<U0>(&mut buf, &mut (), 0);
/// }
/// ```
/// ```compile_fail
/// use block_buffer::{Eager, BufferKind, array::typenum::U256};
///
/// fn f<T: BufferKind>() {
///     let mut buf = core::mem::MaybeUninit::uninit();
///     T::set_pos::<U256>(&mut buf, &mut (), 0);
/// }
/// ```
pub trait Sealed {
    #[cfg(not(feature = "zeroize"))]
    type Pos: Default + Clone;
    #[cfg(feature = "zeroize")]
    type Pos: Default + Clone + zeroize::Zeroize;

    type Overhead: ArraySize;

    const NAME: &'static str;

    /// Get cursor position from `buf` and `pos`.
    ///
    /// # Safety
    /// `buf` and `pos` must be properly initialized (e.g. by calling `set_pos`).
    unsafe fn get_pos<N: BlockSizes>(buf: &Block<N>, pos: &Self::Pos) -> usize;

    /// Write cursor position `val` into `buf`/`pos`.
    fn set_pos<N: BlockSizes>(buf: &mut Block<N>, pos: &mut Self::Pos, val: usize);

    /// Invariant guaranteed by a buffer kind, i.e. with correct
    /// buffer code this function always returns true.
    fn invariant(pos: usize, block_size: usize) -> bool;

    /// Split input data into slice of blocks and tail.
    fn split_blocks<N: BlockSizes>(data: &[u8]) -> (&[Array<u8, N>], &[u8]);
}

impl Sealed for super::Eager {
    type Pos = ();
    type Overhead = U0;
    const NAME: &'static str = "BlockBuffer<Eager>";

    unsafe fn get_pos<N: BlockSizes>(buf: &Block<N>, _pos: &Self::Pos) -> usize {
        // SAFETY: last byte in `buf` for eager hashes is always properly initialized
        let pos = unsafe {
            let buf_ptr = buf.as_ptr().cast::<u8>();
            let last_byte_ptr = buf_ptr.add(N::USIZE - 1);
            ptr::read(last_byte_ptr)
        };
        pos as usize
    }

    #[allow(clippy::cast_possible_truncation)]
    fn set_pos<N: BlockSizes>(buf: &mut Block<N>, _pos: &mut Self::Pos, val: usize) {
        debug_assert!(u8::try_from(val).is_ok());
        // SAFETY: we write to the last byte of `buf` which is always safe
        unsafe {
            let buf_ptr = buf.as_mut_ptr().cast::<u8>();
            let last_byte_ptr = buf_ptr.add(N::USIZE - 1);
            ptr::write(last_byte_ptr, val as u8);
        }
    }

    #[inline(always)]
    fn invariant(pos: usize, block_size: usize) -> bool {
        pos < block_size
    }

    #[inline(always)]
    fn split_blocks<N: BlockSizes>(data: &[u8]) -> (&[Array<u8, N>], &[u8]) {
        Array::slice_as_chunks(data)
    }
}

impl Sealed for super::Lazy {
    type Pos = u8;
    type Overhead = U1;
    const NAME: &'static str = "BlockBuffer<Lazy>";

    unsafe fn get_pos<N: BlockSizes>(_buf_val: &Block<N>, pos: &Self::Pos) -> usize {
        *pos as usize
    }

    #[allow(clippy::cast_possible_truncation)]
    fn set_pos<N: BlockSizes>(_: &mut Block<N>, pos: &mut Self::Pos, val: usize) {
        debug_assert!(u8::try_from(val).is_ok());
        *pos = val as u8;
    }

    #[inline(always)]
    fn invariant(pos: usize, block_size: usize) -> bool {
        pos <= block_size
    }

    #[inline(always)]
    fn split_blocks<N: BlockSizes>(data: &[u8]) -> (&[Array<u8, N>], &[u8]) {
        let (blocks, tail) = Array::slice_as_chunks(data);
        if data.is_empty() || !tail.is_empty() {
            (blocks, tail)
        } else {
            let (tail, blocks) = blocks.split_last().expect("`blocks` can not be empty");
            (blocks, tail)
        }
    }
}

/// Sealed trait implemented for sizes from `U1` to `U255`.
pub trait BlockSizes: ArraySize {}

impl<T> BlockSizes for T where Self: ArraySize + IsLess<U256, Output = True> + NonZero {}
