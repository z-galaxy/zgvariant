# AGENTS.md

This file provides guidance to AI coding agents when working with code in this repository.

For contribution conventions — commit-message format, atomic commits, code layout, and
more — follow the guidelines in [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Code Review Rules

When reviewing a pull request, follow the rules in [`.github/AI_REVIEW.md`](.github/AI_REVIEW.md).

## Project Overview

zgvariant is a serde-based implementation of the [GVariant] binary serialization format,
extracted from the `zvariant` crate ([zbus] project). It's a two-crate workspace: `zgvariant`
(the format implementation) and `zgvariant_derive` (thin proc-macro shells over the codegen
shared with zbus via `zbus_utils`).

Besides the library and its test suite (`zgvariant/tests/`), the repository also has:

- `zgvariant/benches/`: Criterion benchmarks, run with `cargo bench`.
- `zgvariant/fuzz/`: a `cargo-fuzz` target, run with
  `cargo fuzz run --fuzz-dir zgvariant/fuzz gvariant`.
- `test-data/`: a real-world flatpak/ostree summary file, deserialized by a test gated behind
  the `ostree-tests` feature (`cargo test --features ostree-tests`).

## Conventions

- **Commit emoji**: copy the emoji that starts a commit message byte for byte from gimoji's
  [`emojis.json`](https://raw.githubusercontent.com/zeenix/gimoji/refs/heads/main/emojis.json)
  rather than typing it: some end with an invisible variation selector (U+FE0F), and commitlint
  fails CI where the summary line doesn't start with one of them, byte for byte.
- **Formatting**: `cargo +nightly fmt` (the repo's `.rustfmt.toml` uses nightly-only options).
- **MSRV**: 1.89.
- **Line length**: 100 chars, in code and docs alike.
- **Changelog**: `CHANGELOG.md` is managed by [release-plz] — do not hand-edit it. Write a good
  commit message and release-plz will generate the entry at release time.
- **Changelog-skip trailer**: end a commit message with a `Changelog: skip` git trailer to
  keep it out of the user-facing changelog (use for AI-workflow artifacts such as design docs
  and implementation plans).

[release-plz]: https://release-plz.ieni.dev/
[GVariant]: https://developer.gnome.org/documentation/specifications/gvariant-specification-1.0.html
[zbus]: https://github.com/z-galaxy/zbus
