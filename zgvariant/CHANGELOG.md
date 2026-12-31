# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## 2.1.0 - 2026-12-31

### ✨ Added
- Support GVariant's unit type, `()`, which is a structure without fields. It now works in
  signatures, such as `a()`, and as the value of a `Variant`. It's the type of `()`, of unit
  structs, such as `struct Marker;`, and of empty tuple structs, such as `struct Empty();`.
- Convert between `()` and `Structure`, `Variant` and `OwnedVariant`. So types with a `()` in them
  can now have the `Variant` and `OwnedVariant` derive macros.
- Build structures without fields with `StructureBuilder::build`. Previously, it returned
  `Error::EmptyStructure`. Nothing returns this error anymore.
- Add `Signature::contains_gvariant_type`. It tells whether a signature has a type that only
  GVariant has: the maybe type (`m`) or the unit type.
- Implement `FromStr` for `OwnedObjectPath`, so that `"/org/example".parse::<OwnedObjectPath>()`
  works.

### 💥 Breaking
- Give `()` and unit structs the signature `()`. Previously, their signature was empty. For example,
  that of `(u8, (), u8)` was `(yy)`, and is now `(y()y)`. Such a value also no longer aligns the
  containers around it to 8 bytes. So `(1u8, (), 2u8)` now takes 3 bytes. Previously, it took 8.
- Encode empty tuple structs as a zero byte, and also the data of enum variants such as `Reset()`
  and `Reset {}`. Previously, they took no bytes. So a `Vec` of empty tuple structs was decoded as
  an empty one.
- Pad enum variants at their end if their data has a fixed size that isn't a multiple of 4 bytes,
  such as that of a `u8`, a `bool` or a `(u8, u8)`. For example, a variant that holds a `u8` now
  takes 8 bytes. Previously, it took 5.
- Refuse to decode an empty tuple struct inside of a type that serde reads from a buffer, such as an
  untagged enum. Use `()` or a unit struct there instead.

The first three changes give the encodings that the GVariant specification requires, and that GLib
has. But if a program stored such values with an earlier version, decoding them can now fail or give
wrong values.

To convert them, decode them with the earlier version, and encode them again with this one. The
earlier version doesn't read the byte of a unit struct, so use `()` in its types instead. Cargo
can't select 2.0.0 and 2.1.0 together from crates.io. For example, you can get 2.0.0 from git, by
the tag `zgvariant-2.0.0`. Types for it need the attribute `#[zgvariant(crate = "...")]` with its
name in your `Cargo.toml`.

If `()` and unit structs are the only ones of these in your data, you don't need the earlier
version. In the types that read the old data, use a unit struct with the attribute
`#[zgvariant(signature = "")]` in place of each of them, because it still has the earlier encoding.

A `Some` or a `Vec` of empty tuple structs can't be converted from the data alone. It was encoded as
nothing, just like `None` or an empty `Vec`.

### 📦 Dependencies
- Update zbus_utils to 6.3.0.
- Update zcheapstr to 1.3.

### 🗑️ Deprecated
- Deprecate `Signature::contains_maybe`. Use `Signature::contains_gvariant_type` instead. The old
  function now also returns `true` for a unit type inside of a container.

### 📝 Documentation
- Document how much memory a `Variant` takes. This can be many times the size of its encoding.

### 🐛 Fixed
- Encode enum variants that hold a struct, such as `Add(Item)`, or another enum with data, and
  arrays of variants that hold data. Previously, this often failed or caused a panic, and in rare
  cases gave a wrong encoding.
- Write the right framing offsets for the data of tuple and struct variants, such as
  `Named(String, u8)`. Previously, not even zgvariant could decode what it had encoded.
- Write the framing offsets of a container even if all its children take no bytes. Previously, an
  array of empty arrays was decoded as an empty one, and a structure of two empty arrays couldn't be
  decoded.
- Read the byte of a unit struct when decoding. Previously, the next value failed to decode or was
  wrong, and decoding a `Vec` of unit structs never ended.
- Align a unit variant as a structure if its enum also has variants that hold data. Such an enum
  needs a signature written by hand, such as `(ut)`. Previously, zgvariant couldn't decode an array
  of these unit variants, or one that comes after a `u8`.
- Count all structures of enum variants against the limits on nested containers. Previously,
  zgvariant accepted values that are nested too deep.
- Return an error for the signature `(u(as))`, written by hand, on an enum variant that holds a
  `Vec<String>`. Previously, zgvariant encoded such a variant, but couldn't decode it. Its signature
  is `(uas)`. If another program needs `(u(as))`, have the variant hold a `(Vec<String>,)` instead.
- Return an error if a struct with named fields or a tuple is encoded with the signature `y`, or a
  tuple with that of a dictionary. Previously, this caused a panic.
- Return an error if a file descriptor is encoded with the signature `(h)`, or a unit variant with
  `(s)`. Previously, the first was encoded as its number in the process, and the second as its
  index.
- Decode a type that reads the elements of an array as its fields, such as
  `struct Names(String, String)` with the signature `as`. Previously, zgvariant read what follows
  the array from the wrong place. If the array has more elements than the type reads, zgvariant now
  skips the rest of them.
- Refuse a variant whose signature isn't a single type. Previously, zgvariant read the signature
  `yy` as `(yy)`.
- Check the object path in a decoded `Variant`. Previously, an invalid one was accepted.
- Keep a structure that holds a single variant as it is in a `Variant`. Previously, `Variant::new`
  and the conversions of containers into a `Variant` took its signature, `(v)`, for `v`.
- Keep all entries of a dictionary with signatures as its keys in a `Dict` or a `Variant`.
  Previously, most of them were lost.
- Compare a `Signature` with a string that isn't ASCII without a panic. Also tell `(ii)` from
  `xiiy`, and `a(ii)` from `aii`.
- Convert a struct with braces but no fields, such as `struct Foo {}`, to a `Variant` without a
  panic, if it has the `Variant` or `OwnedVariant` derive macro. It's now converted to a zero byte,
  and from any byte, as `Serialize` and `Deserialize` do it. Previously, it was converted from any
  structure.
- Report an error for a tuple struct without fields, such as `struct Foo();`, in the `Variant` and
  `OwnedVariant` derive macros. Previously, they panicked.
- Leave the null byte out of the error for a string that has one. If the string isn't UTF-8 either,
  the error is now `Error::Utf8`.
- Deserialize the value of a `Variant` from a format such as JSON as the type that its signature
  gives. Previously, a number had the type that the format picked. For example, JSON gave a `u64`
  for the signature `u`. So most arrays of numbers failed, and so did dictionaries with numbers as
  their keys. Maybes failed or were lost.
- Return an error if a `Variant` from such a format has a value of another type than its signature
  gives, such as `true` for the signature `u`. Previously, zgvariant accepted this value. The error
  names the type of the value and the one that it expected.
- Deserialize an `OwnedVariant` with `serde_json::from_value` and `serde_json::from_reader`, and an
  `ObjectPath` from JSON that has an escape in the string. Previously, these failed.
- Go by the names of the two fields when deserializing a `Variant` from such a format. Previously,
  zgvariant took the first one for the signature and the second one for the value. A value that
  comes before its signature is now an error. Other fields are ignored.
- Deserialize through `as_variant` from such a format. Previously, not even what
  `as_variant::Serialize` had written could be read.
- Return an error if a structure in a `Variant` from such a format has too few fields. Previously,
  this gave a structure that didn't match its signature.

### ⚡️ Performance
- Decode ASCII strings in a single pass over their bytes. An array of strings of up to 60 bytes
  takes about 50% less time.
- Decode an `a{sv}` in about 15% less time if its strings are borrowed from the data, and an `av` in
  about 10% less. If the strings are copied, both take 5 to 10% less.
- Reduce the size of a `Variant` from 64 to 48 bytes on 64-bit platforms, and from 32 to 24 on
  32-bit ones.
- Move what a decoded value owns into an `OwnedVariant` or an `OwnedStructure`, rather than copy it.
  An `OwnedVariant` of an array of numbers takes less than half the memory while it's decoded.

### 🔒️ Security
- Share the signature of a decoded `Variant` among the containers in it. Previously, each container
  held a copy of its own signature. So a value of many small containers could take thousands of
  times the memory of its encoding. For example, one of 10 kB took 214 MB, and now takes 15 MB.
- Limit the signature of the value in a `Variant` to 255 bytes, as D-Bus does. Encoding or decoding
  a longer one is now an error. So a structure in a `Variant` can have 253 fields at most.
  Previously, 24 kB of data with a long signature could take 2 GB of memory. The limit doesn't hold
  for formats such as JSON.
- Limit a signature that has maybes to 64 nested containers. Previously, one of very many nested
  maybes overflowed the stack, which aborts the process. The limit also holds for the signature of
  an empty maybe or array.
- Deserialize a string in a `Variant` from JSON if it has an escape in it, such as `"a\nb"`.
  Previously, this overflowed the stack, which aborts the process.
- Return an error if a structure has no room for its framing offsets, or if one of them is beyond
  the address space on a 32-bit platform. Previously, this could cause a panic.
- Return `Error::IncorrectType` if a `Structure` has fewer fields than the type that it's converted
  to: a tuple, or a type with the `Variant` or `OwnedVariant` derive macro. Previously, this caused
  a panic.
- Return an error if a `Variant` in a format such as JSON has no value. Previously, this caused a
  panic if the `Variant` was in an enum with a tag.

## 2.0.0 - 2026-10-17

### 💥 Breaking
- Build on zbus_utils 6 instead of zvariant_utils 4. So `Signature` is now the same type as that of
  zbus 6, and no longer that of zvariant 5.
- Rename `Value`, `OwnedValue` and the `as_value` module to `Variant`, `OwnedVariant` and
  `as_variant`, as zbus 6 did, and also the `Value` and `OwnedValue` derive macros. `Value::Value`
  is now `Variant::Variant`. The encoding stays the same. The old names still work, except in
  patterns on `Value::Value`.

### 📦 Dependencies
- Bump the MSRV to 1.89.

### 📝 Documentation
- Recommend the impl form of the bitflags crate for bit flags.

## 1.2.0 - 2026-09-11

### ✨ Added
- Add FilePath::as_c_str.

### 💥 Breaking
- Convert FilePath to std types with TryFrom on every platform.

## 1.1.0 - 2026-08-18

### Removed
- 🔥 Remove the Optional type.

## 1.0.0 - 2026-08-16

### Added
- ✨ Port the GVariant codec from zvariant.
- ✨ Port the Value system from zvariant.
- ✨ Port the foundation and type system from zvariant.

### Changed
- 🚚 Drop the Format parameter from Basic::alignment.
- 🏗️ Scaffold the zgvariant/zgvariant_derive workspace.

### Dependencies
- ⬆️ Switch zvariant_utils to the crates.io release.
- ⬆️ Retarget zvariant_utils git dependency to z-galaxy/zbus.

### Documentation
- 📝 Write the README, migration guide and derive docs.

### Fixed
- 🐛 Fix inherited soundness and robustness issues.
- 🐛 Fix dict-entry framing-offset width at size boundaries.
- 🩹 Address final-review findings.

### Other
- ✏️ Fix typos inherited from zvariant.

### Removed
- 🔥 Drop the born-deprecated vec_to_cstr helper.

### Testing
- ✅ Port gvariant fuzzing from zvariant.
- ✅ Port the gvariant benchmarks from zvariant.
- ✅ Port the gvariant test-suite from zvariant.
