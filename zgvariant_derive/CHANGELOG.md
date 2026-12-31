# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## 2.1.0 - 2026-12-31

### ✨ Added
- Accept GVariant's unit type, `()`, in the `signature` macro, and in the `signature` attribute of
  the derive macros.

### 📦 Dependencies
- Update zbus_utils to 6.3.0.

### 🐛 Fixed
- Convert a struct with braces but no fields, such as `struct Foo {}`, to a zero byte, and from any
  byte, in the code that the `Variant` and `OwnedVariant` derive macros generate. Previously, the
  conversion to a `Variant` panicked.
- Report an error for a tuple struct without fields, such as `struct Foo();`, in these macros.
  Previously, they panicked.

## 2.0.0 - 2026-10-17

### 💥 Breaking
- Rename the `Value` and `OwnedValue` derive macros to `Variant` and `OwnedVariant`. zgvariant still
  has them under the old names too. The code that they generate now needs zgvariant 2.

### 📦 Dependencies
- Move from zvariant_utils 4 to zbus_utils 6.
- Bump the MSRV to 1.89.

## 1.2.0 - 2026-09-11

No changes since 1.1.0: released alongside zgvariant 1.2.0, as the two are kept at the same version.

## 1.1.0 - 2026-08-18

No changes since 1.0.0: released alongside zgvariant 1.1.0, as the two are kept at the same version.

## 1.0.0 - 2026-08-16

### Added
- ✨ Implement the derive shells over zvariant_utils.

### Changed
- 🏗️ Scaffold the zgvariant/zgvariant_derive workspace.

### Documentation
- 📝 Write the README, migration guide and derive docs.

### Fixed
- 🩹 Address final-review findings.
