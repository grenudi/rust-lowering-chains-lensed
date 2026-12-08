---
what: the editor core of the lens - a Rust crate whose document is rust-analyzer's lossless tree, not a text buffer
kept by: rust-lowering-chains-lensed-builder (another session sends it the change)
records in: this repository's tad base (knowledge-base/, through ikb)
branches: ROLE/WHAT, one change each, deleted when it lands; main the only lasting one
---

# rust-lowering-chains-lensed

**The lens** is the author's word for a way of working, not a part of a program: join where a shape is made,
instead of taking what is thrown out at the end. The shape - parts, order, relations - is the truth and is kept as
live data; a representation (text, a file) is a projection, made at the moment someone looks, and nothing relies on
it. It is not Boomerang's get/put lenses, Haskell's optics or LSP's CodeLens (grenudi/one-research, decision
2026-12-08-lens-names-a-way-of-working), and nothing built here is named lens.

This crate is the lens's first editor core. Its document is rust-analyzer's lossless syntax tree of one Rust source
file, linked in as a crate (`ra_ap_syntax`), so the editor and the tree-maker are one Rust program sharing one data
structure - no file, no LSP, no text between them:

- a **keystroke** (`Document::keystroke`) goes to rust-analyzer's incremental reparser, which re-shapes only the
  token or `{}` block it touched, and the whole file only when it cannot;
- a **typed edit** (`Document::edit`) changes the shape through rust-analyzer's `SyntaxEditor`; the part it changed
  is one round of the parser, so the document is always the tree the parser makes;
- the **text** is drawn from the tree when someone looks (`Document::draw`) and written to a file only when the
  lowering chain runs (`Document::write`, for rustc, which reads files).

Every round says what it re-shaped (`Reshaped`: token, block or whole file, the unit's kind, the tokens and bytes
made anew) and the document keeps the count (`Measures`). The question behind it, the measures that chose
rust-analyzer's tree and the next seam (rust-analyzer's analysis still takes text) are grenudi/one-research's
`lens-into-lowering-chain`; this repository holds the building. Ask its base, never read `data/`:
`tad q about --subject document`.

## Use

```toml
[dependencies]
rust-lowering-chains-lensed = { git = "https://github.com/grenudi/rust-lowering-chains-lensed", tag = "v0.1.0" }
```

```rust
use ra_ap_syntax::TextRange;
use rust_lowering_chains_lensed::{Document, Strategy};

let mut doc = Document::open("fn main() { let a = 1; }\n");
let r = doc.keystroke(TextRange::empty(11.into()), " let b = 2;");
assert_eq!(r.strategy, Strategy::Block);
assert_eq!(doc.draw(), "fn main() { let b = 2; let a = 1; }\n");
```

## Map

- `src/lib.rs` - the crate: `Document`, `Reshaped`, `Strategy`, `Measures`
- `tests/` - `no_text_crosses.rs` (carried over from one-research's research: a keystroke re-shapes only what it
  touched, and no byte crosses the kernel between an edit and the shape; alone in its binary), `document.rs` (the
  measures, the projection), `fixtures/broker.rs` (rust-ide-one a3fcb00 `src/broker.rs`, the file the research measured)
- `rhizoid.graph.toml` - the edges rhizoid reads for this repository: grenudi/rust-analyzer, a cutting (our changes on
  `rhizoid/patch`) that the crate is to build against at a cut tag rhizoid writes (item ra-fork-submodule)
- `knowledge-base/` - the tad base: decisions (with what was rejected), research, backlog, the author's turns ([its map](knowledge-base/README.md))
- `Makefile` - `make check-rust` (what the crate's CI runs), `make verify` (the base's)
- `.github/workflows/` - `rust.yml` (fmt, clippy, tests), `tad.yml` (the base, licences), `release.yml`
  (release-please: tags vX.Y.Z from Conventional Commits), `commitlint.yml`

## Licence

0BSD: [LICENSE](LICENSE), per path in [REUSE.toml](REUSE.toml).
