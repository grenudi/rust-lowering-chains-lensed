<!-- Generated from data/ by tad. Do not edit by hand. -->

# Thing Answers

### Row 1

Thing
: document-type

Question
: q-which

Says
: rust_lowering_chains_lensed::Document, one value per open source file

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 2

Thing
: document-type

Question
: q-what

Says
: A Parse<SourceFile> of ra_ap_syntax 0.0.370 with its edition, its token count and its Measures; always the tree rust-analyzer's parser makes

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 3

Thing
: document-type

Question
: q-where

Says
: In the memory of the program that links the crate; nowhere on disk until write(path)

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 4

Thing
: document-type

Question
: q-whose

Says
: The program that opened it; the crate is rust-lowering-chains-lensed-builder's

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 5

Thing
: document-type

Question
: q-ask

Says
: Its methods: tree() (typed SourceFile), errors(), draw() (the text), measures(); each round returns a Reshaped

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 6

Thing
: document-type

Question
: q-whence

Says
: Document::open(text) or open_in(text, edition): the one time text goes in

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 7

Thing
: document-type

Question
: q-why

To
: 2026-12-08-the-document-is-the-tree

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 8

Thing
: document-type

Question
: q-touch

Says
: ra_ap_syntax only: its parser, reparser and SyntaxEditor; the file system only in write(path)

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 9

Thing
: document-type

Question
: q-until

Says
: Dropped with the program; nothing outlives it but what write(path) wrote

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 10

Thing
: document-type

Question
: q-may

Says
: Anyone holding it, by &mut: one writer at a time (Rust's borrow rules); it is Clone, so a copy diverges

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core


### Row 11

Thing
: document-type

Question
: q-proof

Says
: tests/no_text_crosses.rs and tests/document.rs, on CI (rust.yml)

How
: declared

Observed
: 2026-12-08

By
: builder--rust-lowering-chains-lensed--lens-editor-core
