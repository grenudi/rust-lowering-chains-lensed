<!-- Generated from data/ by tad. Do not edit by hand. -->

# Research

<a id="statement-unit-on-broker"></a>
### statement-unit-on-broker

Date
: 2026-12-08

Brief
: A statement typed into a method's body re-shapes that body (STMT_LIST, tick: 1148 of 32529 bytes), not the impl's item list: the research's 37% was a stale offset in its probe

Question
: Which reparser unit does a statement land in (one-research lens-editor-core's first measure; the research reported tick's statement re-shaping the impl's item list, 37% of broker.rs)?

Found
: Measured with the document on rust-ide-one a3fcb00 src/broker.rs, 2026-12-08: a statement typed just after a body's { is re-shaped as that body - the reparser takes the BLOCK_EXPR, whose STMT_LIST holds every new token - in a method (tick: 389 tokens, 1148 of 32529 bytes, 3.5%) as in a free function (lock). The research's probe (src/bin/shape.rs) took every offset before the first keystroke, a letter typed at plan_eviction earlier in the file, so the statement went in one byte short, before tick's {, where the first unit the reparser takes is the impl's ASSOC_ITEM_LIST: the same stale offset gives its numbers exactly (3178 tokens, 11957 bytes). Its fallback line (an unbalanced brace, the whole file) holds: the brace is typed alone and left out. Tests: tests/document.rs a_statement_lands_in_the_body_it_was_typed_into and the_researchs_impl_list_round_was_a_stale_offset.

Sources
: ra-ap-syntax-0-0-370,ra-ap-parser-reparser,one-research-lens-research

About
: document
