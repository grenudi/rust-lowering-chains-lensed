//! The editor core of the lens (the author's way of working: join where the shape is made, keep the shape as live
//! data; the drawn text is a projection). A [`Document`] is rust-analyzer's lossless syntax tree of one Rust source
//! file, held in memory, never a text buffer:
//!
//! - a keystroke goes to rust-analyzer's incremental reparser ([`Document::keystroke`]), which re-shapes only the
//!   token or `{}` block it touched, and the whole file only when it cannot;
//! - a typed edit changes the shape through rust-analyzer's `SyntaxEditor` ([`Document::edit`]);
//! - the text is drawn from the tree when someone looks ([`Document::draw`]) and written to a file only when the
//!   chain runs ([`Document::write`]); nothing reads it back.
//!
//! Every round says what it re-shaped ([`Reshaped`]) and the document keeps the count ([`Measures`]): how often a
//! keystroke falls back to the whole file, and which reparser unit an edit lands in.
//!
//! ```
//! use ra_ap_syntax::TextRange;
//! use rust_lowering_chains_lensed::{Document, Strategy};
//!
//! let mut doc = Document::open("fn main() { let a = 1; }\n");
//! let r = doc.keystroke(TextRange::empty(11.into()), " let b = 2;");
//! assert_eq!(r.strategy, Strategy::Block);
//! assert_eq!(doc.draw(), "fn main() { let b = 2; let a = 1; }\n");
//! ```

use std::path::Path;

use ra_ap_syntax::{
    AstNode, Edition, NodeOrToken, Parse, SourceFile, SyntaxElement, SyntaxError, SyntaxKind,
    SyntaxNode, TextRange, syntax_editor::SyntaxEditor,
};

/// One Rust source file as rust-analyzer's lossless tree. Its tree is always the one rust-analyzer's parser makes:
/// every round of an edit is the parser's.
#[derive(Clone, Debug)]
pub struct Document {
    parse: Parse<SourceFile>,
    edition: Edition,
    tokens: usize,
    measures: Measures,
}

/// How a round re-shaped the tree, in rust-analyzer's reparser's terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// The edit stayed inside one token (a name, a string, a comment, whitespace): that token alone is new.
    Token,
    /// The smallest `{}` block the reparser takes was parsed again; the rest of the tree is shared.
    Block,
    /// The reparser could not stay local (an unbalanced brace, a token that changed its kind outside a block):
    /// the whole file was parsed again. Told by neither the file's first nor its last token being kept, so a file
    /// of one token (a lone comment) reports every round as the whole file, which for it is the same cost.
    WholeFile,
    /// The edit changed nothing.
    Nothing,
}

/// What one round made anew: the unit the reparser took (its kind and its range in the new tree), the tokens and
/// bytes made anew in it, against the whole file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reshaped {
    pub strategy: Strategy,
    pub unit: SyntaxKind,
    pub unit_range: TextRange,
    pub new_tokens: usize,
    pub new_token_bytes: usize,
    pub all_tokens: usize,
    pub all_bytes: usize,
}

/// The document's own count of its rounds: keystrokes and typed edits, each round by strategy, and by the kind of
/// the unit it landed in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Measures {
    pub keystrokes: usize,
    pub edits: usize,
    pub token: usize,
    pub block: usize,
    pub whole_file: usize,
    pub units: Vec<(SyntaxKind, usize)>,
}

impl Measures {
    /// How many rounds landed in a unit of this kind.
    pub fn by_unit(&self, kind: SyntaxKind) -> usize {
        self.units
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or(0, |(_, n)| *n)
    }

    fn count(&mut self, r: &Reshaped) {
        match r.strategy {
            Strategy::Token => self.token += 1,
            Strategy::Block => self.block += 1,
            Strategy::WholeFile => self.whole_file += 1,
            Strategy::Nothing => return,
        }
        match self.units.iter_mut().find(|(k, _)| *k == r.unit) {
            Some((_, n)) => *n += 1,
            None => self.units.push((r.unit, 1)),
        }
    }
}

impl Document {
    /// The first shape, made from a file's text in the current edition: the one time text goes into the tree.
    pub fn open(text: &str) -> Document {
        Document::open_in(text, Edition::CURRENT)
    }

    /// The first shape, made from a file's text in the given edition.
    pub fn open_in(text: &str, edition: Edition) -> Document {
        let parse = SourceFile::parse(text, edition);
        let tokens = tokens_in(&parse.syntax_node().into());
        Document {
            parse,
            edition,
            tokens,
            measures: Measures::default(),
        }
    }

    /// The tree, typed: rust-analyzer's `SourceFile`.
    pub fn tree(&self) -> SourceFile {
        self.parse.tree()
    }

    /// The parser's errors and the validator's, on the tree as it is. The tree is always the one a full parse gives;
    /// the errors are rust-analyzer's incremental merge of them, which can differ from a full parse's by one or two
    /// after a round (its merge_errors).
    pub fn errors(&self) -> Vec<SyntaxError> {
        self.parse.errors()
    }

    /// A keystroke (or a paste): `delete` replaced by `insert`, re-shaped by rust-analyzer's incremental reparser.
    /// A keystroke that changes nothing (the text at `delete` is `insert` already) is a round of nothing.
    ///
    /// # Panics
    ///
    /// When `delete` reaches past the file or splits a character, inside rust-analyzer.
    pub fn keystroke(&mut self, delete: TextRange, insert: &str) -> Reshaped {
        self.measures.keystrokes += 1;
        if self.parse.syntax_node().text().slice(delete) == insert {
            return self.unchanged();
        }
        self.reparse(delete, insert)
    }

    /// A typed edit: `change` edits the shape through a `SyntaxEditor` on the document's tree. The part it changed
    /// is handed to the reparser as one round, so the document stays the tree the parser makes: where the editor's
    /// shape and the parser's differ (a node the parser would not build), the parser's is kept.
    pub fn edit(&mut self, change: impl FnOnce(&SyntaxEditor, &SourceFile)) -> Reshaped {
        self.measures.edits += 1;
        let old = self.parse.syntax_node();
        let (editor, root) = SyntaxEditor::new(old.clone());
        let file = SourceFile::cast(root).expect("a document's root is a source file");
        change(&editor, &file);
        let edited = editor.finish();
        match covering_change(&old, edited.new_root()) {
            None => self.unchanged(),
            Some((was, now)) if text_of(&was) == text_of(&now) => self.unchanged(),
            Some((was, now)) => self.reparse(was.text_range(), &text_of(&now)),
        }
    }

    /// The text, drawn from the tree for someone to look at: a projection, never read back.
    pub fn draw(&self) -> String {
        self.parse.syntax_node().text().to_string()
    }

    /// Writes the drawn text to `path`: done when the chain runs (rustc reads files), not on an edit.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.draw())
    }

    /// The count of this document's rounds.
    pub fn measures(&self) -> &Measures {
        &self.measures
    }

    fn reparse(&mut self, delete: TextRange, insert: &str) -> Reshaped {
        let old = self.parse.syntax_node();
        let parse = self.parse.reparse(delete, insert, self.edition);
        let new = parse.syntax_node();
        let reshaped = match covering_change(&old, &new) {
            None => return self.unchanged(),
            Some((was, now)) => self.reshaped(&old, &new, &was, &now),
        };
        self.parse = parse;
        self.tokens = reshaped.all_tokens;
        self.measures.count(&reshaped);
        reshaped
    }

    fn reshaped(
        &self,
        old: &SyntaxNode,
        new: &SyntaxNode,
        was: &SyntaxElement,
        now: &SyntaxElement,
    ) -> Reshaped {
        let whole_file = !shares_an_end(old, new);
        let (strategy, unit) = match now {
            _ if whole_file => (Strategy::WholeFile, NodeOrToken::Node(new.clone())),
            NodeOrToken::Token(_) => (Strategy::Token, now.clone()),
            NodeOrToken::Node(_) => (Strategy::Block, now.clone()),
        };
        let new_tokens = tokens_in(&unit);
        let all_tokens = if whole_file {
            new_tokens
        } else {
            self.tokens - tokens_in(was) + new_tokens
        };
        Reshaped {
            strategy,
            unit: unit.kind(),
            unit_range: unit.text_range(),
            new_tokens,
            new_token_bytes: u32::from(unit.text_range().len()) as usize,
            all_tokens,
            all_bytes: u32::from(new.text_range().len()) as usize,
        }
    }

    fn unchanged(&self) -> Reshaped {
        let root = self.parse.syntax_node();
        Reshaped {
            strategy: Strategy::Nothing,
            unit: root.kind(),
            unit_range: TextRange::empty(0.into()),
            new_tokens: 0,
            new_token_bytes: 0,
            all_tokens: self.tokens,
            all_bytes: u32::from(root.text_range().len()) as usize,
        }
    }
}

/// The smallest pair of elements - one in the old tree, its counterpart in the new - outside which the two trees
/// share every green node and token. Found from the root down, following the one child that differs, so it costs
/// the path to the change, never the whole tree. None when the trees are one.
fn covering_change(old: &SyntaxNode, new: &SyntaxNode) -> Option<(SyntaxElement, SyntaxElement)> {
    if same(&old.clone().into(), &new.clone().into()) {
        return None;
    }
    let (mut was, mut now) = (old.clone(), new.clone());
    loop {
        let before: Vec<SyntaxElement> = was.children_with_tokens().collect();
        let after: Vec<SyntaxElement> = now.children_with_tokens().collect();
        let mut differing =
            (0..before.len().min(after.len())).filter(|&i| !same(&before[i], &after[i]));
        let only = match (
            before.len() == after.len(),
            differing.next(),
            differing.next(),
        ) {
            (true, Some(i), None) => i,
            _ => return Some((was.into(), now.into())),
        };
        match (&before[only], &after[only]) {
            (NodeOrToken::Node(b), NodeOrToken::Node(a)) if b.kind() == a.kind() => {
                (was, now) = (b.clone(), a.clone())
            }
            (b, a) => return Some((b.clone(), a.clone())),
        }
    }
}

/// Whether two elements are one green node or token: one allocation, shared between two trees.
fn same(a: &SyntaxElement, b: &SyntaxElement) -> bool {
    green_address(a) == green_address(b)
}

fn green_address(e: &SyntaxElement) -> usize {
    match e {
        NodeOrToken::Node(n) => n.green() as *const _ as *const u8 as usize,
        NodeOrToken::Token(t) => t.green() as *const _ as *const u8 as usize,
    }
}

/// Whether the new tree kept the old one's first or last token: a whole-file parse makes every token anew, an
/// incremental round keeps all outside its unit.
fn shares_an_end(old: &SyntaxNode, new: &SyntaxNode) -> bool {
    let end =
        |a: Option<ra_ap_syntax::SyntaxToken>, b: Option<ra_ap_syntax::SyntaxToken>| match (a, b) {
            (Some(a), Some(b)) => same(&a.into(), &b.into()),
            _ => false,
        };
    end(old.first_token(), new.first_token()) || end(old.last_token(), new.last_token())
}

fn tokens_in(e: &SyntaxElement) -> usize {
    match e {
        NodeOrToken::Token(_) => 1,
        NodeOrToken::Node(n) => n
            .descendants_with_tokens()
            .filter(|d| d.as_token().is_some())
            .count(),
    }
}

fn text_of(e: &SyntaxElement) -> String {
    match e {
        NodeOrToken::Token(t) => t.text().to_owned(),
        NodeOrToken::Node(n) => n.text().to_string(),
    }
}
