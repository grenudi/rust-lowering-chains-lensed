<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="editor-core"></a>
### The editor core of the lens: a Rust crate whose document is rust-analyzer's Parse<SourceFile>, not a text buffer - keystrokes through Parse::reparse, typed edits through SyntaxEditor, text drawn only when shown, written only when the chain runs

Status
: done

Note
: Moved here from one-research's lens-editor-core (the author, 2026-12-08: a repository of its own). Built 2026-12-08 and released as v0.1.0 (PR 1, release PR 2): src/lib.rs, Document; its first measures are Reshaped per round and Measures per document (rounds by strategy - token, block, whole file - and by unit kind). Next: analysis-holds-the-tree, blocked upstream.

About
: document

Opened
: 2026-12-08

Needs
: build

Proof
: tests/no_text_crosses.rs a_keystroke_reshapes_only_what_it_touched_and_no_text_crosses (carried over from one-research's tests/tree.rs) and tests/document.rs, passing on CI


<a id="parse-from-a-green-tree"></a>
### A Parse<SourceFile> made from a green tree: ra_ap_syntax has no public way (Parse::new is private), so a SyntaxEditor edit is committed as one reparse round of the part it changed

Status
: open

Note
: Seen 2026-12-08 building editor-core (decision 2026-12-08-the-document-is-the-tree): SyntaxEditor gives a SyntaxNode; Parse::new(green, errors) is private, SyntaxTreeBuilder::finish makes every green anew. What we do meanwhile is not a workaround but the document's rule - the tree is the parser's - and costs a round of the parser over the changed part (a rename: one token). If upstream offers it, the editor's own shape (and what the parser would not build) could be kept.

Waits
: the author's go to ask rust-analyzer upstream (one-research lens-tree-asked-upstream): asked together with it, never sent from here

About
: document

Opened
: 2026-12-08

Needs
: research

Proof
: a test: a SyntaxEditor edit that inserts a node keeps the editor's green node in the document (shared, not re-made)


<a id="analysis-holds-the-tree"></a>
### rust-analyzer's analysis host holds the document's own tree: the next step, its test the_analysis_host_holds_the_editors_tree (one-research research/lens-into-lowering-chain/2026-12-08/lens/tests/analysis.rs) carried over when it can pass

Status
: open

Note
: Recorded, not built (brief 2026-12-08): the host takes a file's whole text (32592 bytes per 3-byte keystroke, 0 of 16181 elements shared, one-research runs.txt). When lens-host-takes-the-tree lands, the test moves here against Document and ra_ap_ide joins the crate.

Waits
: one-research lens-host-takes-the-tree (a fork of rust-analyzer's base-db), blocked by lens-tree-asked-upstream: the author's go to ask upstream

About
: document

Opened
: 2026-12-08

Needs
: build

Proof
: the_analysis_host_holds_the_editors_tree passes against Document


<a id="ra-fork-submodule"></a>
### rust-analyzer as a rhizoid cutting under grenudi, consumed as a Cargo git dependency at a cut tag rhizoid writes, edited through a worktree of the cutting

Status
: open

Note
: 2026-12-08 (decision 2026-12-08-rust-analyzer-taken-as-a-rhizoid-cutting, research ra-fork-measured): the cutting exists (rhizoid add: grenudi/rust-analyzer, rhizoid/patch, recorded in rhizoid.graph.toml); the git dependency (package = syntax) and the edit loop through a cutting worktree with a local [patch] are measured - a probe edit failed 4 of tests/document.rs, rust-ide-one went to definition in the worktree. Left: the Cargo.toml pin, a cut tag written by rhizoid bump - rhizoid cannot cut dated releases yet. The id keeps the submodule's name; the item is the cutting.

Waits
: rhizoid's owner: cut tags after dated releases (rhizoid backlog cuttings-take-dated-release-tags), so a pin exists for rhizoid to write; and the consumer's build against a cutting worktree, a local [patch] rhizoid writes and removes (consumer-builds-against-cutting-worktree) - until then no override lands here

About
: ra-fork

Opened
: 2026-12-08

Needs
: build

Proof
: an edit in the cutting changes this crate's build and tests, and Zed (rust-ide-one) goes to definition and shows diagnostics across both - measured in the cutting's form (diagnostics were measured only with the dropped submodule); the pin a cut tag rhizoid wrote

Rank
: 1
