//! What the fixtures can't show: spans across every kind of line ending.

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_span::GetSpan;

use crate::parse;

fn text(source: &str, span: oxc_span::Span) -> &str {
    &source[span.start as usize..span.end as usize]
}

#[test]
fn spans_are_utf8_offsets_across_line_endings() {
    // "é" is two bytes, and lines end with `\r\n`, `\r` and U+2028.
    let source = "// é\r\n/* é */ const é = 1;\r/** é\u{2028} */\nexport type A = {a: ?string};";
    let allocator = Allocator::default();
    let parsed = parse(&allocator, source);
    assert!(parsed.errors.is_empty());
    let Statement::ExportDeclaration(export) = &parsed.program.body[1] else {
        panic!("Expected an export");
    };
    assert_eq!(text(source, export.span), "export type A = {a: ?string};");
    assert_eq!(
        text(source, export.declaration.span()),
        "type A = {a: ?string};"
    );
    let Declaration::TSTypeAliasDeclaration(alias) = &export.declaration else {
        panic!("Expected a type alias");
    };
    let TSType::TSTypeLiteral(literal) = &alias.type_annotation else {
        panic!("Expected a type literal");
    };
    let TSSignature::TSPropertySignature(property) = &literal.members[0] else {
        panic!("Expected a property");
    };
    let annotation = property.type_annotation.as_ref().unwrap();
    let TSType::TSUnionType(union) = &annotation.type_annotation else {
        panic!("Expected `?string` to be a union");
    };
    assert_eq!(text(source, union.span), "?string");
    assert!(matches!(union.types[0], TSType::TSStringKeyword(_)));
    assert!(matches!(union.types[1], TSType::TSNullKeyword(_)));
    assert!(matches!(union.types[2], TSType::TSUndefinedKeyword(_)));
}
