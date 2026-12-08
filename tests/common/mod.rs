// What the tests share: finding a function in the document's tree as it is now.
use ra_ap_syntax::{AstNode, SourceFile, TextSize, ast, ast::HasName};

pub fn function(file: &SourceFile, name: &str) -> ast::Fn {
    file.syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .find(|f| f.name().is_some_and(|n| n.text() == name))
        .unwrap_or_else(|| panic!("no fn {name}"))
}

/// Where a function's name ends, in the tree as it is now.
pub fn name_end(file: &SourceFile, name: &str) -> TextSize {
    function(file, name)
        .name()
        .unwrap()
        .syntax()
        .text_range()
        .end()
}

/// Where a function's body opens: just after its `{`, in the tree as it is now.
pub fn body_start(file: &SourceFile, name: &str) -> TextSize {
    function(file, name)
        .body()
        .unwrap()
        .stmt_list()
        .unwrap()
        .l_curly_token()
        .unwrap()
        .text_range()
        .end()
}
