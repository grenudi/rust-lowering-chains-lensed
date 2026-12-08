// The document's measures and its projection (decision 2026-12-08-the-document-is-the-tree). The sources edited are
// captured text: this crate's own src/lib.rs, and tests/fixtures/broker.rs - rust-ide-one a3fcb00 src/broker.rs, the
// file one-research's research lens-into-lowering-chain measured on 2026-12-08 (890 lines, 32506 bytes).
mod common;

use common::{body_start, function, name_end};
use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, TextRange, ast::HasName, ast::make};
use rust_lowering_chains_lensed::{Document, Strategy};

const SOURCE: &str = include_str!("../src/lib.rs");
const BROKER: &str = include_str!("fixtures/broker.rs");

/// The check that an incremental round is right: the document's tree is the one a full parse of its drawn text gives.
fn as_full_parse(doc: &Document, what: &str) {
    let full = SourceFile::parse(&doc.draw(), Edition::CURRENT);
    assert_eq!(
        format!("{:#?}", full.syntax_node()),
        format!("{:#?}", doc.tree().syntax()),
        "{what}: the tree a full parse gives"
    );
}

/// The round's count of the file's tokens is the tree's, counted again.
fn counts_true(doc: &Document, r: &rust_lowering_chains_lensed::Reshaped) {
    let tokens = doc
        .tree()
        .syntax()
        .descendants_with_tokens()
        .filter(|e| e.as_token().is_some())
        .count();
    assert_eq!(
        r.all_tokens, tokens,
        "the file's tokens, kept round by round: {r:?}"
    );
}

// The first measure: how often a keystroke falls back to the whole file. An unbalanced brace does (the research's
// fallback on broker.rs, 2026-12-08: 32552 of 32552 bytes re-lexed); a letter does not.
#[test]
fn the_document_counts_its_fallbacks_to_the_whole_file() {
    let mut doc = Document::open(BROKER);
    doc.keystroke(
        TextRange::empty(name_end(&doc.tree(), "plan_eviction")),
        "s",
    );
    let brace = doc.keystroke(TextRange::empty(body_start(&doc.tree(), "tick")), "{");
    assert_eq!(
        (brace.strategy, brace.unit),
        (Strategy::WholeFile, SyntaxKind::SOURCE_FILE),
        "{brace:?}"
    );
    assert_eq!(
        brace.new_tokens, brace.all_tokens,
        "the whole file re-lexed: {brace:?}"
    );
    as_full_parse(&doc, "after the fallback");

    let m = doc.measures();
    assert_eq!(
        (m.keystrokes, m.token, m.block, m.whole_file),
        (2, 1, 0, 1),
        "{m:?}"
    );
    assert_eq!(
        (
            m.by_unit(SyntaxKind::IDENT),
            m.by_unit(SyntaxKind::SOURCE_FILE)
        ),
        (1, 1),
        "{m:?}"
    );
}

// The second measure: which reparser unit a statement lands in - the body it was typed into (its STMT_LIST), in a
// method as in a free function. tick's body is 1148 of broker.rs's 32529 bytes (3.5%), measured here 2026-12-08.
#[test]
fn a_statement_lands_in_the_body_it_was_typed_into() {
    let mut doc = Document::open(BROKER);
    doc.keystroke(
        TextRange::empty(name_end(&doc.tree(), "plan_eviction")),
        "s",
    );
    let in_method = doc.keystroke(
        TextRange::empty(body_start(&doc.tree(), "tick")),
        "\n        let seen = 1;",
    );
    let in_free = doc.keystroke(
        TextRange::empty(body_start(&doc.tree(), "lock")),
        "\n    let seen = 1;",
    );
    assert_eq!(
        (
            in_method.strategy,
            in_method.unit,
            in_method.new_token_bytes
        ),
        (Strategy::Block, SyntaxKind::STMT_LIST, 1148),
        "{in_method:?}"
    );
    assert_eq!(
        (in_free.strategy, in_free.unit),
        (Strategy::Block, SyntaxKind::STMT_LIST),
        "{in_free:?}"
    );
    as_full_parse(&doc, "after both statements");
}

// The research's "a statement typed into tick re-shapes the impl's item list, 37% of the file" (one-research,
// lens-into-lowering-chain, runs.txt 2026-12-08) was its probe's offset taken before the letter typed earlier in
// plan_eviction: one byte short, the statement went in before tick's `{`, where only the impl's whole item list can
// be parsed again. The same stale offset here gives its numbers exactly: 3178 tokens, 11957 bytes.
#[test]
fn the_researchs_impl_list_round_was_a_stale_offset() {
    let mut doc = Document::open(BROKER);
    let stale = body_start(&doc.tree(), "tick");
    doc.keystroke(
        TextRange::empty(name_end(&doc.tree(), "plan_eviction")),
        "s",
    );
    let r = doc.keystroke(TextRange::empty(stale), "\n        let seen = 1;");
    assert_eq!(
        (r.strategy, r.unit, r.new_tokens, r.new_token_bytes),
        (Strategy::Block, SyntaxKind::ASSOC_ITEM_LIST, 3178, 11957),
        "{r:?}"
    );
}

// A typed edit that changes nothing is a round of nothing; one that renames goes through the reparser as one token.
#[test]
fn a_typed_edit_is_one_round_of_the_parser() {
    let mut doc = Document::open(SOURCE);
    let none = doc.edit(|_, _| {});
    assert_eq!(none.strategy, Strategy::Nothing);
    let renamed = doc.edit(|editor, file| {
        let name = function(file, "draw").name().unwrap();
        editor.replace(name.syntax().clone(), make::name("drawn").syntax().clone());
    });
    assert_eq!(
        (renamed.strategy, renamed.unit, renamed.new_tokens),
        (Strategy::Token, SyntaxKind::IDENT, 1),
        "{renamed:?}"
    );
    assert_eq!((doc.measures().edits, doc.measures().token), (2, 1));
    as_full_parse(&doc, "after the rename");
}

// The text is a projection: drawn from the tree when someone looks, written to a file only when the chain runs.
#[test]
fn the_text_is_drawn_from_the_tree_and_written_only_when_the_chain_runs() {
    let mut doc = Document::open(SOURCE);
    assert_eq!(
        doc.draw(),
        SOURCE,
        "lossless: the drawn text is the text the shape was made from"
    );
    doc.keystroke(TextRange::empty(name_end(&doc.tree(), "open")), "_it");
    let dir = std::env::temp_dir().join(format!(
        "rust-lowering-chains-lensed-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("lib.rs");
    doc.write(&path).unwrap();
    let written = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(written, doc.draw());
    assert!(written.contains("fn open_it("));
}

// A round that changes nothing is a round of nothing, keystroke or typed edit; a typed edit that adds a node (the
// child count changes) is one round of the parser too, its count of tokens kept.
#[test]
fn nothing_changed_is_no_round_and_an_added_node_is_one() {
    let mut doc = Document::open(SOURCE);
    let at = name_end(&doc.tree(), "draw");
    let same = doc.keystroke(
        TextRange::new(at - ra_ap_syntax::TextSize::of("draw"), at),
        "draw",
    );
    assert_eq!(same.strategy, Strategy::Nothing, "{same:?}");
    let renamed_to_itself = doc.edit(|editor, file| {
        let name = function(file, "draw").name().unwrap();
        editor.replace(name.syntax().clone(), make::name("draw").syntax().clone());
    });
    assert_eq!(
        renamed_to_itself.strategy,
        Strategy::Nothing,
        "{renamed_to_itself:?}"
    );
    assert_eq!(
        (
            doc.measures().token,
            doc.measures().block,
            doc.measures().whole_file
        ),
        (0, 0, 0)
    );

    let added = doc.edit(|editor, file| {
        let body = function(file, "tokens_in")
            .body()
            .unwrap()
            .stmt_list()
            .unwrap();
        let stmt = make::ext::expr_unit();
        editor.insert(
            ra_ap_syntax::syntax_editor::Position::after(body.l_curly_token().unwrap()),
            make::expr_stmt(stmt).syntax().clone(),
        );
    });
    assert_ne!(added.strategy, Strategy::Nothing, "{added:?}");
    assert!(doc.draw().contains("{();"), "the statement is in the shape");
    counts_true(&doc, &added);
    as_full_parse(&doc, "after the added statement");
}
