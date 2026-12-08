<!-- Generated from data/ by tad. Do not edit by hand. -->

# Decisions

<a id="2026-12-08-the-editor-core-has-a-repository-of-its-own"></a>
### 2026-12-08-the-editor-core-has-a-repository-of-its-own

Date
: 2026-12-08

Brief
: The editor core lives in grenudi/rust-lowering-chains-lensed (the author's choice), made like rust-ide-one: base in knowledge-base/, cargo and tad checks, 0BSD, public; nothing is named lens

Decision
: 1. The lens editor core has a repository of its own, grenudi/rust-lowering-chains-lensed, public; one crate of the same name at its root. 2. Made as rust-ide-one is: a tad base in knowledge-base/ (tad init, then ideal-knowledge-base's follow.sh at 0.34.1; its own subjects table), AGENTS.md and CLAUDE.md, a Makefile (check-rust, verify), CI for the crate (fmt, clippy -D warnings, tests) and the base (make verify, licences), Conventional Commits, release-please for its versions (tags vX.Y.Z; a library, taken as a git dependency at its tag), 0BSD (REUSE.toml). Owned by rust-lowering-chains-lensed-builder. 3. Its words follow one-research's 2026-12-08-lens-names-a-way-of-working: the repository's name is the author's; inside, nothing is named lens - the document is Document, its rounds Reshaped and Measures. The question and its research stay in one-research; this base holds the building.

Why
: The author, 2026-12-08T09:14:50+01:00: a new repository, 'to keep it simple' (turn 2026-12-08-091450), answering the Top's question rust-ide-one or a new one. The brief asked for it to be made as our other Rust tool repositories are (rust-ide-one, tad-engine), by the ecosystem's starts.

Rejected
: rust-ide-one: the author chose a repository of its own. A crate named lens-editor-core: names a part lens, which 2026-12-08-lens-names-a-way-of-working rules out. The base at the root (one-research's shape): it mixes data/ and docs/ with the crate's src/ and tests/; rust-ide-one keeps a crate's base in knowledge-base/. tad init's workflow inside knowledge-base/.github: GitHub runs only the root's, and its path to install-tad.sh is the root's; the root's workflow is rust-ide-one's form instead. A binary release through the package conveyor: a library has no binary to build.

About
: repository


<a id="2026-12-08-the-document-is-the-tree"></a>
### 2026-12-08-the-document-is-the-tree

Date
: 2026-12-08

Brief
: The document is rust-analyzer's Parse<SourceFile>, always the parser's tree: keystrokes via Parse::reparse, a SyntaxEditor edit committed as one reparse of the part it changed; every round measured

Decision
: 1. A Document holds one source file as ra_ap_syntax's Parse<SourceFile> (=0.0.370, pinned: its API moves weekly) and its edition; the text goes in once, at open. 2. A keystroke (delete a range, insert a string) goes to Parse::reparse: one token, else the smallest {} unit the reparser takes, else the whole file. 3. A typed edit is a closure over a SyntaxEditor on the document's tree; the smallest node or token outside which the editor's tree shares every green with the document's is found from the root down (the path to the change, never the whole tree), and that part is handed to Parse::reparse as one round, so the document is always the tree the parser makes. 4. Each round returns Reshaped - its strategy (Token, Block, WholeFile, Nothing), the unit's kind and range, the tokens and bytes made anew against the whole file - and the document counts its rounds (Measures: keystrokes, edits, by strategy, by unit kind): the first measures of one-research's lens-editor-core. A round is the whole file when neither the first nor the last token of the file was kept. 5. draw() makes the text from the tree when someone looks; write(path) writes it when the chain runs; nothing reads it back.

Why
: Carries out one-research's 2026-12-08-the-lens-joins-at-rust-analyzers-tree, point 1, and its measured probe: a letter re-lexes one token, a statement its body, the whole file only on an unbalanced brace, and no byte crosses the kernel (tests/no_text_crosses.rs, carried over). Point 3's rule follows from ra_ap_syntax itself: no public call makes a Parse from a green tree (backlog parse-from-a-green-tree), and keeping the parser's tree means every later keystroke can be re-shaped incrementally.

Rejected
: Holding SyntaxEditor's new root as the document: no Parse can be made from it, so the next keystroke could only re-parse the drawn text whole - text between the edit and the shape. Rebuilding a Parse through SyntaxTreeBuilder: every green made anew, nothing shared. A text buffer diffed into the tree: the seam the lens removes. Counting new elements by a set of every green address (the research's probe): the whole tree per round; the walk down the one differing child costs the path. Telling a fallback by the unit being the root: in a file of one item the walk stops inside it; the first and last token kept or not is the reparser's own signature.

About
: document

Research
: statement-unit-on-broker

Tracked by
: editor-core


<a id="2026-12-08-rust-analyzer-s-source-joins-the-project-space"></a>
### 2026-12-08-rust-analyzer-s-source-joins-the-project-space

Date
: 2026-12-08

Brief
: rust-analyzer's source joins the project space as a grenudi fork carried by rhizoid, a shallow submodule the crate builds against under the ra_ap_* names

Decision
: One fork of rust-analyzer (parser, syntax and base-db live in one repository) under grenudi, carried by rhizoid: upstream tracked automatically, our changes a topic with tags, pins moved only by rhizoid. A shallow git submodule in this repository; Cargo path dependencies into it renamed to the ra_ap_* names the code uses. rowan stays the published crate unless a change needs it. Nothing is sent to rust-analyzer upstream without the author's go.

Why
: The author's turns 2026-12-08-122815 (control of the source for the experiments, edit it directly, highlights and go-to-definition in the IDE, one project space) and 2026-12-08-123418 (his go, under a lane owner); the Top's answer between them.

Rejected
: Depending on the published ra_ap_* crates only: their source cannot be altered for an experiment. A vendored copy: loses upstream tracking. Forking only the AST crates as separate repositories: parser, syntax and base-db share one workspace and one history.

About
: ra-fork

Scope
: rust-lowering-chains-lensed builders; rhizoid (carries the fork); the lane coordinator

Tracked by
: ra-fork-submodule


<a id="2026-12-08-rust-analyzer-taken-as-a-rhizoid-cutting"></a>
### 2026-12-08-rust-analyzer-taken-as-a-rhizoid-cutting

Date
: 2026-12-08

Brief
: rust-analyzer joins as a rhizoid cutting, consumed as a Cargo git dependency at a cut tag rhizoid writes; edits go through a worktree of the cutting - no submodule

Decision
: In place of the submodule: grenudi/rust-analyzer is a rhizoid cutting (made by rhizoid add, recorded in this repository's rhizoid.graph.toml; tracking master pristine, our changes on rhizoid/patch or topics). The crate consumes it as a Cargo git dependency renamed to ra_ap_syntax (package = syntax) at a cut tag that rhizoid writes and bumps, gate make check-rust. The source is edited in a worktree of the cutting (AGENT_WORKTREES/rust-analyzer/rhizoid/NAME), and our build and the editor see it through a local [patch] on the fork's URL that is never committed. Until rhizoid can cut rust-analyzer's dated releases, the crate stays on the published ra_ap_syntax 0.0.370 (the same source as tag 2026-12-07) and no pin is moved by hand.

Why
: The author's turn of 2026-12-08 (he said submodule, but rhizoid's own reasoning chose other git machinery for this); rhizoid's decisions 2026-11-23-reference-edge and 2026-11-23-cuttings-live-in-the-graph and its done item cutting-as-cargo-dependency; research ra-fork-measured (the git dependency and the worktree loop measured).

Rejected
: A shallow submodule (the amended decision): rhizoid rejected it - it puts the reference inside the tree, where it is built and merged - and has no gitlink pin. A Cargo git rev or plain upstream tag pinned by hand until a cut exists: a pin rhizoid does not move, which it is meant to own (practice: gaps raised, not bent around). A committed path dependency into a worktree: a path on one machine, absent in CI.

About
: ra-fork

Research
: ra-fork-measured

Amends
: 2026-12-08-rust-analyzer-s-source-joins-the-project-space

Scope
: rust-lowering-chains-lensed builders; rhizoid (carries the cutting, writes the pin); the lane coordinator

Tracked by
: ra-fork-submodule
