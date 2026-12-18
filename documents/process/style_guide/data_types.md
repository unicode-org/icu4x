Data Types
==========

This page is part of the [ICU4X Style Guide](README.md). Rules are **required** or **suggested**; see the [Preamble](README.md#preamble).

## Zero-copy in DataProvider structs :: required

All data structs that can be passed through the DataProvider pipeline must support *zero-copy deserialization:* in practice, no heap allocations should be required when deserializing from Bincode-like formats. This means that if the type involves variable-length data like strings, vectors, and maps, it must use a zero-copy type backed by a byte buffer to represent them.

Data structs with zero-copy data should have a `'data` lifetime parameter.

In order to enable zero-copy deserialization via Serde, the `#[serde(borrow)]` annotation is most likely required. However, be aware of [known bugs](https://github.com/serde-rs/serde/issues/2016) regarding `#[serde(borrow)]` with `Option` types.

Examples of types that can be used in zero-copy data structs:

- Strings: `Cow<'data, str>`, except as noted below
- Vectors of fixed-width types: `ZeroVec<'data, T>`
    - Examples: `ZeroVec<'data, u32>`, `ZeroVec<'data, TinyStr8>`
- Vectors of variable-width types: `VarZeroVec<'data, T>`
    - Example: `VarZeroVec<'data, str>`
- Maps: `ZeroMap<'data, K, V>`
    - Example: `ZeroMap<'data, TinyStr4, str>`

In addition to supporting zero-copy deserialization, data structs should also support being fully owned (`'static`). For example, `&str` or `&T` require that the data be borrowed from somewhere, and so cannot be used in a data struct. `Cow` and all the other types listed above support the optional ownership model.

**Why:** Blob data is a byte buffer that is loaded at runtime. A zero-copy struct borrows from that buffer, so loading copies nothing to the heap. Compiled data uses the same struct with `'static` borrows, and datagen builds it from owned values, so each field must be able to borrow and to own. Without `#[serde(borrow)]`, serde deserializes a `Cow` as `Cow::Owned`, which allocates.

**❌ Don't:**

```rust
pub struct CityNames<'data> {
    pub names: Vec<String>,         // allocates on every load
    pub separator: Cow<'data, str>, // no #[serde(borrow)]: allocates too
}
```

**✅ Do:**

```rust
#[derive(Clone, Debug, PartialEq, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_foo::provider))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct CityNames<'data> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub names: VarZeroVec<'data, str>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub separator: Cow<'data, str>,
}
```

Real examples: `ListFormatterPatterns` in `components/list/src/provider/mod.rs` and `WeekdayNames` in `components/datetime/src/provider/names.rs`.

**Enforcement:** `cargo make bakeddata` deserializes every payload with an allocator that counts allocations, and fails if a marker allocates (`ZeroCopyCheckExporter` in `tools/make/bakeddata/src/main.rs`). There are two lists of exceptions: `EXPECTED_VIOLATIONS`, where each entry is a bug to fix before stabilization, and `EXPECTED_TRANSIENT_VIOLATIONS`, for markers that allocate memory and free it again while deserializing (for example, to validate data). Ask the ICU4X team before you add a marker to either list.

## Conventions for strings in structs :: suggested

Main issue: [#113](https://github.com/unicode-org/icu4x/issues/113), [#571](https://github.com/unicode-org/icu4x/issues/571)

When structs with public fields contain strings, use the following type conventions:

- `Cow<'data, str>` for data provider structs (those with `'data`).
- `String` for source data structs (with no lifetime).
- `&str` if the struct does not need to own the string.
- [TinyStr](https://github.com/zbraniecki/tinystr) if the string is ASCII-only.

## Pre-validation of options :: suggested

Main issue: [#158](https://github.com/unicode-org/icu4x/issues/158)

When a variable or struct field needs to adhere to certain invariants, such as a currency code being 3 letters or significant digits being between 0 and 20, use a type that can only represent valid option values.

```rust
// BAD
#[derive(Default)]
#[non_exhaustive]
struct MyStructOptions {
    /// Must be between 0 and 20
    pub fraction_digits: usize,
}

// GOOD
#[derive(Default)]
struct FractionDigits(usize);
enum Error {
    OutOfBounds,
}
impl FractionDigits {
    fn try_new(value: usize) -> Result<Self, Error> {
        if value >= 0 && value <= 20 {
            Ok(Self(value))
        } else {
            Err(Error::OutOfBounds)
        }
    }
}
#[derive(Default)]
#[non_exhaustive]
struct MyStructOptions {
    pub fraction_digits: FractionDigits,
}
```

## Pre-parsed fields (exotic types) :: suggested

Main issue: [#523](https://github.com/unicode-org/icu4x/issues/523)

Data in memory should be fully parsed and ready to use. For example, if a data struct contains a datetime pattern, that pattern should be represented as a `Pattern`, not as a string. We call these *exotic types*.

Keep the following in mind when using exotic types:

1. **Stability:** Since exotic types become part of the serialization format of the data struct, their serialized form must remain stable, according to the data struct versioning requirements discussed in [data_pipeline.md](../../design/data_pipeline.md).
2. **Zero-Copy:** If the exotic type involves variable-length data (like a string or a vector), it must also support zero-copy deserialization, as described above. This means that such an exotic type must have a lifetime parameter and internal `Cow`s or `ZeroVec`s for data storage.
3. **Patching:** The exotic type should support an owned (`'static`) mode to allow users to patch their own data into a data struct, as explained above.
4. **Data Integrity:** In most cases, it is insufficient to auto-derive `serde::Deserialize` on an exotic type. Deserialization must perform data validation in order to retain internal invariants of the exotic type.

If it is not possible to obey these requirements in an exotic type, use a standard type instead, but make sure that it requires minimal parsing and post-processing.

## Keep the serialized layout of stable data structs :: required

Main policy: [`data_versioning.md`](../data_versioning.md)

Once a data struct ships in a stable release, its serialized form must not change: keep the same serialized fields, in the same order, with the same types. You can add an enum variant at the end (see [Aspects of Data File Versioning](../data_versioning.md#iv-aspects-of-data-file-versioning)). The Rust struct itself can change if hand-written serde impls keep the serialized form, as in the example below.

A *data struct* is the type that a data marker loads, that is, the type passed to `icu_provider::data_marker!`, such as `DecimalSymbols<'static>` for `DecimalSymbolsV1`. Data structs live in a crate's `provider` module.

> [!NOTE]
> * Types used as fields in data structs can still affect the serialization of the data struct, so this rule **indirectly** applies to many non-data struct types such as `GroupingSizes` inside `DecimalSymbols`.
> * This rule does not cover markers of experimental components or markers behind the `unstable` feature, which can still change.
> * This rule doesn't cover formatters, options, preferences, or error types.

**Why:** Within a major version, older code must read newer data files, and newer code must read older ones ([with caveats](../data_versioning.md#iii-data-file-versioning)). Postcard, the blob data format, doesn't store field names; it reads fields in order. So if the serialized fields of a stable data struct change, existing data files break, even after all data in the repo is regenerated.

**❌ Don't:** Remove a field from a released data struct:

```diff
 icu_provider::data_marker!(TimezoneNamesEssentialsV1, TimeZoneEssentials<'static>);

 #[derive(PartialEq, Debug, Clone, Default, yoke::Yokeable, zerofrom::ZeroFrom)]
 #[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
 #[cfg_attr(feature = "datagen", databake(path = icu_datetime::provider::time_zones))]
 #[cfg_attr(feature = "serde", derive(serde::Deserialize))]
 pub struct TimeZoneEssentials<'data> {
     #[cfg_attr(feature = "serde", serde(borrow))]
     pub offset_separator: Cow<'data, str>,
     // ... offset_pattern ...
-    #[cfg_attr(feature = "serde", serde(borrow))]
-    pub offset_zero: Cow<'data, str>,
     #[cfg_attr(feature = "serde", serde(borrow))]
     pub offset_unknown: Cow<'data, str>,
 }
```

**✅ Do:** Keep the serialized layout with hand-written serde impls, or add a new marker next to the old one ([Retain Old Keys When Possible](../data_versioning.md#ii-retain-old-keys-when-possible)). [#8250](https://github.com/unicode-org/icu4x/pull/8250) removed `offset_zero` from the Rust struct, but the serde impls in `components/datetime/src/provider/time_zones.rs` still read the field and write a placeholder:

```rust
// Deserialize: read the old field, then drop it.
let Raw { offset_separator, offset_pattern, offset_unknown, offset_zero: _offset_zero } =
    Raw::deserialize(deserializer)?;

// Serialize (datagen only): write a placeholder, so old code can read new data.
offset_zero: Cow::Borrowed(""),
```

**Enforcement:** Code review. Changes to serialized data show up in the `provider/data/*/fingerprints.csv` diff.
