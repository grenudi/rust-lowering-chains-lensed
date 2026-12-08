// The test of decision 2026-12-08-the-document-is-the-tree, carried over from one-research's research
// lens-into-lowering-chain (research/lens-into-lowering-chain/2026-12-08/lens/tests/tree.rs,
// a_keystroke_reshapes_only_what_it_touched_and_no_text_crosses, passing against the probe on 2026-12-08), now run
// against the document: a keystroke re-shapes only what it touched, a typed edit changes the shape itself, and no
// byte crosses the kernel between an edit and the shape. Alone in its test binary: /proc/self/io counts the whole
// process, so no other test may run beside it. The source edited is this crate's own src/lib.rs.
mod common;

use common::{body_start, function, name_end};
use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange, ast::HasName, ast::make};
use rust_lowering_chains_lensed::{Document, Strategy};

const SOURCE: &str = include_str!("../src/lib.rs");

/// The kernel's own count of this process's I/O: [bytes read, bytes written, read calls, write calls]. Looking
/// costs a read of /proc/self/io itself.
fn io() -> [u64; 4] {
    let text = std::fs::read_to_string("/proc/self/io").expect("/proc/self/io is readable");
    let field = |name: &str| -> u64 {
        text.lines()
            .find_map(|l| {
                l.strip_prefix(name)
                    .map(|v| v.trim().parse().expect("a number"))
            })
            .expect("field in /proc/self/io")
    };
    [
        field("rchar:"),
        field("wchar:"),
        field("syscr:"),
        field("syscw:"),
    ]
}

#[test]
fn a_keystroke_reshapes_only_what_it_touched_and_no_text_crosses() {
    let mut doc = Document::open(SOURCE);

    // What two looks at the kernel's count cost with nothing between them: the baseline.
    let (b0, b1) = (io(), io());
    let io_before = io();
    let letter = doc.keystroke(TextRange::empty(name_end(&doc.tree(), "open")), "s");
    let after_letter = doc.clone();
    let stmt = doc.keystroke(
        TextRange::empty(body_start(&doc.tree(), "tokens_in")),
        "\n    let seen = 1;",
    );
    let after_stmt = doc.clone();
    let typed = doc.edit(|editor, file| {
        let name = function(file, "write").name().unwrap();
        editor.replace(
            name.syntax().clone(),
            make::name("write_out").syntax().clone(),
        );
    });
    let io_after = io();

    assert_eq!(
        (letter.strategy, letter.new_tokens),
        (Strategy::Token, 1),
        "a letter re-lexes one token: {letter:?}"
    );
    assert_eq!(
        stmt.strategy,
        Strategy::Block,
        "a statement re-shapes its block: {stmt:?}"
    );
    assert!(
        stmt.new_token_bytes * 20 < stmt.all_bytes,
        "a statement re-shapes less than 5% of the file: {stmt:?}"
    );
    assert_eq!(
        (typed.strategy, typed.new_tokens),
        (Strategy::Token, 1),
        "a typed rename makes one token: {typed:?}"
    );
    for (d, what) in [
        (&after_letter, "letter"),
        (&after_stmt, "statement"),
        (&doc, "typed edit"),
    ] {
        let full = SourceFile::parse(&d.draw(), Edition::CURRENT);
        assert_eq!(
            format!("{:#?}", full.syntax_node()),
            format!("{:#?}", d.tree().syntax()),
            "{what}: the tree a full parse gives"
        );
    }
    assert!(
        doc.draw().contains("fn write_out("),
        "the typed edit is in the shape"
    );
    assert_eq!(
        io_after[3] - io_before[3],
        b1[3] - b0[3],
        "no write between an edit and the shape"
    );
    assert_eq!(io_after[1] - io_before[1], b1[1] - b0[1], "no byte written");
    assert_eq!(
        io_after[2] - io_before[2],
        b1[2] - b0[2],
        "no read but the looks at /proc/self/io themselves"
    );
    assert_eq!(
        io_after[0] - io_before[0],
        b1[0] - b0[0],
        "no byte read but theirs"
    );
}
