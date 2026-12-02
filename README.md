# Explicit Layout

Attribute macro for `#[repr(C)]` structs with explicit field offsets. Conveniently define structs that mirror partly known or reverse-engineered layouts.

Offsets, overlaps, alignment, and struct size are all checked at compile time, so a wrong layout does not compile.

```sh
cargo add explicit_layout
```


## Quick Example

Decorate a struct with `#[explicit_layout]`. Specify field offsets with `#[offset(N)]`.

```rust
use core::ffi::c_char;
use explicit_layout::explicit_layout;

#[explicit_layout] // #[repr(C)] is implied by #[explicit_layout]
struct Example {
    // No #[offset(N)] in the very first field means offset of 0
    health: u32,
    stamina: u32,

    // Decorated field followed by undecorated fields:
    // `x` is placed at 0x60, the others are placed in order after `x`
    #[offset(0x60)]
    x: f32,
    y: f32,
    z: f32,

    // Offsets don't need to be in order; `name` is placed before `x`
    #[offset(0x30)]
    name: *const c_char,
}
```

Expands to roughly:

```rust,ignore
#[repr(C)]
struct Example {
    health: u32,
    stamina: u32,
    __padding1: Padding<0x28>,
    name: *const c_char,
    __padding2: Padding<0x28>,
    x: f32,
    y: f32,
    z: f32,
}

const _: () = {
    assert!(offset_of!(Example, health) == 0x0);
    assert!(offset_of!(Example, x) == 0x60);
    assert!(offset_of!(Example, name) == 0x30);
};
```

The macro adds new fields to your struct so as a rule of thumb, **place `#[explicit_layout]` above any `#[derive]`s** so they see the final struct.


## Struct `repr`

For packed structs, pass `packed` (or `packed(N)`) to the macro; specifying `#[repr(packed)]` separately is explicitly disallowed.

```rust
use core::ffi::c_void;
use explicit_layout::explicit_layout;

#[explicit_layout(packed)]
struct Example {
    id: u8,
    unaligned_pointer: *const c_void,

    #[offset(0xB)]
    unaligned_qword: i64,
}
```

`#[repr(C)]` is implied and specifying it separately is also disallowed.

`#[repr(align(N))]` is allowed (and as usual, cannot be combined with `packed`).


## Struct Size

Use `size = N` to enforce a struct size.

```rust
use core::ffi::c_void;
use explicit_layout::explicit_layout;

#[explicit_layout(size = 0x18)]
struct Example {
    // 0x8 bytes of padding generated here

    #[offset(0x8)]
    name: *const c_void,

    // 0x8 bytes of trailing padding to reach `size`
}
```

The requested size must be a multiple of the struct's alignment, and must allow enough space for all its fields.


## The `Padding<N>` Type

Padding fields use the `Padding<N>` type, which implements `Default`, `Clone`, `Copy`, and `Debug`. `Debug` prints `..` so padding doesn't flood debug output.

To reference this type, the macro must know the crate's path. If the path is different for you (e.g. renamed in `Cargo.toml` or re-exported from another crate), you may use `crate = path` to let the macro know what path to use.

```toml
[dependencies]
foo = { package = "explicit_layout", version = "0.1" }
```

```rust,ignore
#[foo::explicit_layout(crate = foo)]
struct Example {
    #[offset(8)]
    test: u32,
}
```


## Limitations

Limitations marked with a 🟨 may be addressed in the future. Those marked with 🟥 are unlikely to be lifted.

* 🟨 `#[offset(N)]` values must be literals
* 🟨 `size = N` value must be a literal
* 🟨 `#[cfg()]` on fields is not supported
* 🟥 Generic structs are not supported
* 🟥 Unit and tuple structs are not supported
* 🟥 Field names `__padding0`, `__padding1`, etc. are reserved


## Prior Art

* [Memory Layout](https://docs.rs/memory-layout/)

  Similar syntax and approach, but applies `repr(C, packed)`.
  
  Requires every field to specify an offset in ascending order.

* [Offsetter](https://docs.rs/offsetter/)

  Uses a declarative (`macro_rules!`) function-like macro, with its own field syntax.

  Requires every field to specify an offset in ascending order.
  
  Checks alignment unconditionally (so `packed` isn't supported).

* [Struct Layout](https://docs.rs/struct_layout/)

  Similar features but different use cases, allowing for overlapping values and relying on generated getter and setter methods to access them.
  
  Requires all fields to implement `Copy` and not implement `Drop` for safety.

* [Lazy-RE](https://docs.rs/lazy-re/)

  Similar syntax and approach, but requires `repr(C, packed)`.
  
  Rewrites reference types to `usize`.

### How is Explicit Layout different?

* Supports but does not require or enforce `packed`/`packed(N)`
* Offsets may be specified in any order
* Doesn't require all fields to specify an offset
* Generates compile-time assertions for every specified offset
* Allows for a struct size to be specified, checked at compile time
