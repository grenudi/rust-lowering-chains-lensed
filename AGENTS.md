# AGENTS.md - rust-lowering-chains-lensed

**Owner**: `rust-lowering-chains-lensed-builder` - the role that keeps this repository, whichever session holds it
(signing as `builder--rust-lowering-chains-lensed--PURPOSE.RUN`), its owner session titled
`lc-rlcl-o--lane-coordinator--rust-lowering-chains-lensed--owner`, which starts its builders (decision
2026-12-09-one-lasting-owner-per-project); another session sends it the change and does not
land here itself.

The editor core of the lens (the author's way of working: join where the shape is made; the drawn text is a
projection): one Rust crate whose document is rust-analyzer's lossless tree, not a text buffer. Its tad knowledge
base is in `knowledge-base/` - the decisions that shaped it (with what was rejected), its research, its backlog and
the author's words that led to them; how to ask it and record in it: [knowledge-base/AGENTS.md](knowledge-base/AGENTS.md)
(tad and ikb find it from anywhere here). The question behind it, and its research, are grenudi/one-research's
(`lens-into-lowering-chain`). Setup once: `make setup`. Check like CI: `make check-rust verify`. Record with `ikb`,
then `make verify`; land with `land`. Nothing goes to rust-analyzer upstream without the author's go.
