#![no_std]
#![doc = include_str!("../README.md")]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/RustCrypto/media/6ee8e381/logo.svg",
    html_favicon_url = "https://raw.githubusercontent.com/RustCrypto/media/6ee8e381/logo.svg"
)]
#![warn(clippy::pedantic)]

/// Define a `macro_rules!` selector for a word size.
///
/// List the `cfg` predicates that justify using 64-bit words on a 32-bit target.
/// Any matching predicate promotes the target. An empty list keeps the pointer
/// width. An explicit `--cfg cpubits="16"`, `"32"`, or `"64"` takes precedence.
///
/// Attributes apply to the generated macro. Use `#[macro_export]` to export it
/// at the crate root alongside public types that depend on the selected width.
/// Callers get the defining crate's choice even if they compile with different flags.
///
/// ```
/// cpubits::define_macro! {
///     /// Select code that matches the layout of `Word`.
///     #[macro_export]
///     word_bits {
///         all(target_arch = "arm", target_feature = "v7"),
///         target_arch = "wasm32",
///     }
/// }
///
/// word_bits! {
///     16 => { pub type Word = u16; }
///     32 => { pub type Word = u32; }
///     64 => { pub type Word = u64; }
/// }
/// ```
///
/// The selector accepts the same arms as [`cpubits!`]. Within the defining
/// crate, invoke it by its bare name after the definition. For a crate-local
/// path, omit `#[macro_export]` and add `pub(crate) use word_bits as bits;`.
/// Only the defining crate needs to [declare the custom `cfg`](index.html#overrides).
#[macro_export]
macro_rules! define_macro {
    ($(#[$attr:meta])* $name:ident { $($promote:meta),* $(,)? }) => {
        $crate::define_macro! {
            @select { $(#[$attr])* $name $ } any($($promote),*)
        }
    };

    // Bind the width here. If we emitted the predicates inside the
    // selector, a caller could pick a different width from the defining crate.
    (@select $definition:tt $promote:meta) => {
        ::core::cfg_select! {
            cpubits = "16" => { $crate::define_macro! { @emit 16 $definition } }
            cpubits = "32" => { $crate::define_macro! { @emit 32 $definition } }
            cpubits = "64" => { $crate::define_macro! { @emit 64 $definition } }
            target_pointer_width = "16" => { $crate::define_macro! { @emit 16 $definition } }
            any(target_pointer_width = "64", all(target_pointer_width = "32", $promote)) => {
                $crate::define_macro! { @emit 64 $definition }
            }
            target_pointer_width = "32" => { $crate::define_macro! { @emit 32 $definition } }
            _ => { ::core::compile_error!("unsupported target pointer width"); }
        }
    };

    // Pass a literal dollar sign as a token so the repetition belongs to the
    // generated macro. Keep $crate bound to cpubits for transitive callers.
    (@emit $bits:tt { $(#[$attr:meta])* $name:ident $d:tt }) => {
        $(#[$attr])*
        macro_rules! $name {
            ($d($d arms:tt)*) => {
                $crate::__select! { $bits; $d($d arms)* }
            };
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __select {
    // Split a grouped arm into two ordinary arms before selecting one.
    ($bits:tt; 16 | 32 => $small:tt $(64 => $large:tt)?) => {
        $crate::__select! { $bits; 16 => $small 32 => $small $(64 => $large)? }
    };
    ($bits:tt; $(16 => $small:tt)? 32 | 64 => $large:tt) => {
        $crate::__select! { $bits; $(16 => $small)? 32 => $large 64 => $large }
    };

    // Check all arms on every target. Fill in missing arms with empty bodies
    // so a single arm can guard items or statements.
    ($bits:tt; $(16 => { $($a:tt)* })? $(32 => { $($b:tt)* })? $(64 => { $($c:tt)* })?) => {
        $crate::__select! { @$bits { $($($a)*)? } { $($($b)*)? } { $($($c)*)? } }
    };

    // Strip the selected arm's braces to avoid introducing a new scope.
    (@16 { $($code:tt)* } $b:tt $c:tt) => { $($code)* };
    (@32 $a:tt { $($code:tt)* } $c:tt) => { $($code)* };
    (@64 $a:tt $b:tt { $($code:tt)* }) => { $($code)* };
}

define_macro! {
    /// Select code using the default word size.
    ///
    /// List widths in ascending order. Adjacent widths can share an arm with
    /// `|`. If the selected width is absent, the macro emits nothing.
    ///
    /// ```
    /// cpubits::cpubits! {
    ///     16 | 32 => { type Word = u32; }
    ///     64 => { type Word = u64; }
    /// }
    ///
    /// const BITS: u32 = cpubits::cpubits! {
    ///     16 | 32 => { 32 }
    ///     64 => { 64 }
    /// };
    /// assert_eq!(BITS, Word::BITS);
    /// ```
    #[macro_export]
    cpubits {
        all(target_arch = "arm", target_feature = "v7"),
        target_arch = "wasm32",
    }
}

/// Word size in bits selected by the default [`cpubits!`] macro.
pub const CPUBITS: u32 = cpubits! {
    16 => { 16 }
    32 => { 32 }
    64 => { 64 }
};

#[test]
fn default_width() {
    let expected = if cfg!(cpubits = "16") {
        16
    } else if cfg!(cpubits = "32") {
        32
    } else if cfg!(cpubits = "64")
        || cfg!(target_arch = "wasm32")
        || cfg!(all(target_arch = "arm", target_feature = "v7"))
    {
        64
    } else {
        usize::BITS
    };

    assert_eq!(CPUBITS, expected);
}
