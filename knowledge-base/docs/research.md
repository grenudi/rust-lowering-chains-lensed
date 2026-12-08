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


<a id="ra-fork-measured"></a>
### ra-fork-measured

Date
: 2026-12-08

Brief
: rust-analyzer's crates build here from grenudi's cutting as a renamed Cargo git dep, and from a cutting worktree by a local patch; rhizoid cannot cut dated releases

Question
: Can rust-analyzer's source be a grenudi fork carried by rhizoid that Cargo builds against, edited directly with the editor across both?

Found
: Measured 2026-12-08 in builder/ra-fork-submodule, first as a submodule, then - on the author's correction - as rhizoid's cutting.
(1) The fork. `rhizoid add rust-lang/rust-analyzer now` (rhizoid 0.3.15) forked into grenudi/rust-analyzer, cloned ~/Projects/grenudi/rust-analyzer, pushed rhizoid/patch (master + .rhizoid/module.toml, 658bdccc) and recorded the [[fork]] edge in this repository's rhizoid.graph.toml (rhizoid's coordinator: a cutting is recorded in the graph of the repository that consumes it).
(2) Cargo takes rust-analyzer's crates from outside their workspace. In the source crates/syntax is `syntax` 0.0.0 inheriting from rust-analyzer's own root (ra_ap_syntax 0.0.370 is the publish pipeline's rename), so the dependency is renamed: `ra_ap_syntax = { git = "https://github.com/grenudi/rust-analyzer", rev = ..., package = "syntax" }` built and passed every test (first fetch 25 s), as did a path into a submodule. Cargo.lock changes only in the four ra crates. The published 0.0.370 sources equal tag 2026-12-07 (ab4c80c6) file for file.
(3) The edit loop before any cut tag: a worktree of the cutting at AGENT_WORKTREES/rust-analyzer/rhizoid/NAME and a local, uncommitted .cargo/config.toml `[patch."https://github.com/grenudi/rust-analyzer"] syntax = { path = WORKTREE/crates/syntax }` build our crate against it: a probe in crates/syntax/src/parsing/reparsing.rs (incremental_reparse always None) failed 4 of tests/document.rs's 6, reverted green. rust-ide-one's definition of incremental_reparse answered from the worktree's file; with the submodule an error planted in the fork showed as a diagnostic (E0308) on the fork's file, served by a second rust-analyzer rooted at the fork's workspace (~1.6-2.7 GB). Zed's window was not looked at by eye.
(4) Why no submodule: rhizoid's decision 2026-11-23-reference-edge rejects a submodule (it puts the reference inside the tree, where it is built and merged); a cutting (2026-11-23-cuttings-live-in-the-graph) is consumed as a Cargo git tag rhizoid writes and bumps (rhizoid backlog cutting-as-cargo-dependency). The submodule also measured: it built, CI could check it out shallow, and git's `submodule add --depth 1 -b BRANCH` fails on a non-default branch.
(5) Gaps for rhizoid's owner: its cut tags parse a release as dot-separated numbers (text::cut_order), and rust-analyzer's releases are dated tags (2026-12-07), so no RELEASE-cut.N exists to pin (rhizoid backlog cuttings-take-dated-release-tags); a [[tool]] pin is a tag, never a rev, so until a cut exists rhizoid can write no pin for this cutting. The edit loop measured in (3) is by hand, outside rhizoid: rhizoid makes the worktree but does not say how a consumer builds against it (consumer-builds-against-cutting-worktree: a local [patch] in .cargo/config.toml, kept out of the commit, that rhizoid writes, removes and reports); no override lands here until it does. A gitlink pin kind (pin-kind-submodule-gitlink) is filed too, no longer needed here.

About
: ra-fork


<a id="ra-fork-cut-tag-measured"></a>
### ra-fork-cut-tag-measured

Date
: 2026-12-08

Brief
: rust-analyzer pinned at rhizoid's cut tag 2026-12-07-cut.1; use-worktree changes our tests, use-tag restores; the bridge misses fork edits in our crate's diagnostics

Question
: Does the crate build from the cut tag rhizoid writes, does an edit in a cutting worktree reach our tests through use-worktree and back through use-tag, and does rust-ide-one go to definition and show diagnostics across both?

Found
: Measured 2026-12-08 with rhizoid 0.3.16 (git-rhizoid/rhizoid v0.3.16, #67 #68), in the cutting's form.
1. Pin. rhizoid.graph.toml: cut_tags = "" on the [[fork]] grenudi/rust-analyzer; a [[tool]] ra_ap_syntax (source grenudi/rust-analyzer, tag_prefix "", tag_suffix "-cut.N", pin Cargo.toml key dependencies.ra_ap_syntax.tag, gate make check-rust, also Cargo.lock). `rhizoid update grenudi/rust-analyzer now` tagged and pushed 2026-12-07-cut.1 (658bdccc, rhizoid/patch's tip: upstream master c8e2fba1 plus .rhizoid/module.toml). Cargo.toml takes ra_ap_syntax = { git = grenudi/rust-analyzer, tag = "2026-12-07-cut.1", package = "syntax" }, written once at the tag rhizoid wrote (as rhizoid's own tests pin a cut); syntax, parser, stdx and edition 0.0.0 now come from that tag in Cargo.lock in place of ra_ap_* 0.0.370 from crates.io. make check-rust green (fmt, clippy -D warnings, 6+1+1 tests). rhizoid status: the pin current.
2. Edit loop. A worktree of the cutting at the tag (AGENT_WORKTREES/rust-analyzer/rhizoid/ra-fork-edit-loop); `rhizoid use-worktree grenudi/rust-analyzer WT` wrote the marked [patch."https://github.com/grenudi/rust-analyzer"] syntax -> WT/crates/syntax into .cargo/config.toml, kept out through .git/info/exclude; status said patched-to-worktree (drift). A probe in incremental_reparse (return None on any insert) failed 4 of 6 tests in tests/document.rs. `rhizoid use-tag` removed the file; with the probes still in the worktree the tests passed again, 6 of 6. Finding: after use-tag, Cargo.lock still names the worktree path until cargo relocks (cargo test --locked refuses; any cargo command without --locked rewrites it back to the tag).
3. Zed's bridge (rust-ide-one). Go to definition from this crate (incremental_reparse) answered from the worktree file, the probe line in it. Diagnostics in the cutting: a bridge rooted at the worktree reported the probe E0308 at reparsing.rs:29 once its cargo check over rust-analyzer's workspace finished (about 9 minutes). Diagnostics in this crate from an edit in the cutting: not shown - a probe that gave Parse::reparse a fourth argument (cargo check: E0061 at our src/lib.rs call) left this crate's bridge with no diagnostic, and its hover still gave the old three-argument signature more than ten minutes later: the bridge for this crate does not see a change on disk to a file outside its workspace folder. A gap for rust-ide-one's owner, not worked around here. Zed's own window not looked at by eye.

About
: ra-fork

Supersedes
: ra-fork-measured
