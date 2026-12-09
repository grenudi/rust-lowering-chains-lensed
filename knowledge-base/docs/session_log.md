<!-- Generated from data/ by tad. Do not edit by hand. -->

# Session Log

<a id="2026-12-08-the-repository-and-the-core"></a>
### The repository made and the editor core built

Entry date
: 2026-12-08

Done
: Made grenudi/rust-lowering-chains-lensed (public) with its base (tad init, ideal-knowledge-base 0.34.1), checks and release; built Document tests first - the research's test carried over, then the measures; found the research's 37% statement round was a stale offset (research statement-unit-on-broker). Recorded the author's turn, two decisions, three backlog items.

Considered
: Keeping SyntaxEditor's tree as the document; a set of green addresses per round; the base at the root. The programmer's review (no correctness bug; 7000 random keystrokes kept the tree equal to a full parse and the token count true) led to: no-op rounds report Nothing, checkout@v7, rust-version 1.98, tags vX.Y.Z, CI through make check-rust, docs for panics, one-token files and the incremental errors (which can differ from a full parse's by one or two: rust-analyzer's merge_errors).

Rejected
: See 2026-12-08-the-document-is-the-tree and 2026-12-08-the-editor-core-has-a-repository-of-its-own.

About
: repository

---


<a id="2026-12-08-ra-fork-measured"></a>
### rust-analyzer's fork became a rhizoid cutting; the submodule was measured and dropped

Entry date
: 2026-12-08

Done
: rhizoid add made grenudi/rust-analyzer (rhizoid/patch), recorded in rhizoid.graph.toml. Measured a shallow submodule, then - on the author's correction - the cutting's form: a renamed Cargo git dependency and the edit loop through a cutting worktree with a local [patch]; probe edits failed our tests, rust-ide-one went to definition across (research ra-fork-measured). The Cargo pin waits on rhizoid cutting dated releases.

Considered
: A shallow submodule with path dependencies (built, CI could check it out); [patch.crates-io] onto the source crates; forking rowan.

Rejected
: The submodule: rhizoid's decision 2026-11-23-reference-edge rejects it, and the author corrected his word. [patch.crates-io]: the source crates are syntax 0.0.0, not ra_ap_syntax 0.0.370. rowan: no change needs it yet. A pin by hand until a cut exists: rhizoid's to move.

About
: ra-fork

---


<a id="2026-12-08-ra-fork-pinned-at-cut-tag"></a>
### rust-analyzer pinned at rhizoid's cut tag

Entry date
: 2026-12-08

Done
: Installed rhizoid 0.3.16; set cut_tags on the cutting and a [[tool]] edge for ra_ap_syntax; rhizoid update tagged 2026-12-07-cut.1; Cargo.toml and Cargo.lock take the syntax crate from that tag; measured use-worktree / use-tag and rust-ide-one across both (research ra-fork-cut-tag-measured).

Considered
: Pinning the plain upstream tag 2026-12-07 first and letting bump move it to the cut; writing the tag rhizoid wrote, as rhizoid's own tests pin a cut.

Rejected
: A plain upstream tag as the first pin: rhizoid never moves a pin to or from a plain upstream tag the fork carries, it would drop the patches. Forcing the bridge to reload or restarting it to show diagnostics: that bends around the gap; it goes to rust-ide-one's owner.

About
: ra-fork

---


<a id="2026-12-09-0bsd-said-once"></a>
### 0BSD said once

Entry date
: 2026-12-09

Done
: By the practice licence-said-once (creation-guidelines/software-engineering-canon #57; the author's ask and go of 2026-12-09, carried by b-ia-zbe): REUSE.toml and its SPDX lines removed, knowledge-base/bin/check-licences.sh and its CI step in .github/workflows/tad.yml removed, the README's licence section made one line. LICENSE was already 0BSD and Cargo.toml already says license = "0BSD".

Considered
: check-licences.sh is idealkb's generic file: the pin job may lay it back until ideal-knowledge-base releases its removal; unwired, it is harmless - delete it again then.

About
: repository
