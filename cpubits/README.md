# [RustCrypto]: CPU bits selection

[![crate][crate-image]][crate-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
![Apache2/MIT licensed][license-image]
![Rust Version][rustc-image]
[![Project Chat][chat-image]][chat-link]

Select a word size at compile time and share that choice with other crates.
Works in `no_std` with no dependencies.

[Documentation][docs-link]

## Choosing a word size

The default `cpubits!` macro follows the target's pointer width, with two
exceptions. On 32-bit targets it selects 64-bit words for `wasm32` and for
`arm` when rustc reports `target_feature = "v7"`. The `CPUBITS` constant
gives the selected width in bits.

```rust
cpubits::cpubits! {
    16 => { pub type Word = u16; }
    32 => { pub type Word = u32; }
    64 => { pub type Word = u64; }
}

assert_eq!(Word::BITS, cpubits::CPUBITS);
```

## Defining a selector

Different operations can favor different word sizes on the same target.
For example, WebAssembly has 64-bit integers, but a 64 x 64-bit product
with a 128-bit result can require several instructions. A crate can use
64-bit words in its public API and a different width for internal arithmetic.

Use `define_macro!` to list the `cfg` predicates that justify promoting a 32-bit
target to 64-bit words. Any match is sufficient. An empty list keeps the
pointer width.

```rust
cpubits::define_macro! {
    /// Select the word size used by this crate's public types.
    #[macro_export]
    cpubits {
        all(target_arch = "arm", target_feature = "v7"),
        target_arch = "wasm32",
    }
}

cpubits! {
    16 => { pub type Word = u16; }
    32 => { pub type Word = u32; }
    64 => { pub type Word = u64; }
}
```

The generated `macro_rules!` macro has ordinary textual scope. Define it
before the modules that use it and call it as `cpubits!` in that crate.
With `#[macro_export]`, a library named `bigint` also exposes
`bigint::cpubits!` to callers. The library evaluates the predicates once,
so callers get the same layout even if they build with different flags.

```rust
# use cpubits as bigint;
// Match the public word layout of a 256-bit integer.
bigint::cpubits! {
    16 => { type Words = [u16; 16]; }
    32 => { type Words = [u32; 8]; }
    64 => { type Words = [u64; 4]; }
}

// Choose a separate representation for private arithmetic.
cpubits::define_macro! { field_bits {} }
field_bits! {
    16 | 32 => { type FieldWord = u32; }
    64 => { type FieldWord = u64; }
}
```

Omit `#[macro_export]` to keep the selector local. A module can also use
`pub(crate) use field_bits as bits;` to share its selector within the crate.

## Overrides

Set `cpubits` to `"16"`, `"32"`, or `"64"` to force a particular width.
An override takes precedence over every selector defined with those flags.

```console
$ RUSTFLAGS='--cfg cpubits="32"' cargo test
```

Crates that invoke `define_macro!` should declare the override in `Cargo.toml` for
the `unexpected_cfgs` lint. Crates that only use a selector can omit it.

```toml
[lints.rust.unexpected_cfgs]
level = "warn"
check-cfg = ['cfg(cpubits, values("16", "32", "64"))']
```

## License

Licensed under either of:

 * [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
 * [MIT license](https://opensource.org/license/mit)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

[//]: # (badges)

[crate-image]: https://img.shields.io/crates/v/cpubits.svg
[crate-link]: https://crates.io/crates/cpubits
[docs-image]: https://docs.rs/cpubits/badge.svg
[docs-link]: https://docs.rs/cpubits/
[build-image]: https://github.com/RustCrypto/utils/actions/workflows/cpubits.yml/badge.svg
[build-link]: https://github.com/RustCrypto/utils/actions/workflows/cpubits.yml
[license-image]: https://img.shields.io/badge/license-Apache2.0/MIT-blue.svg
[rustc-image]: https://img.shields.io/badge/rustc-1.95+-blue.svg
[chat-image]: https://img.shields.io/badge/zulip-join_chat-blue.svg
[chat-link]: https://rustcrypto.zulipchat.com/#narrow/stream/260052-utils

[//]: # (general links)

[RustCrypto]: https://github.com/rustcrypto
