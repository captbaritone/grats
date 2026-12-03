//! Parses Flow with Flow's own parser (`flow_parser`), and converts its AST
//! into oxc's TypeScript AST. Grats reads a Flow file through the same AST as
//! a TypeScript file, so its extractor, its JSDoc rules and its name
//! resolution apply to Flow unchanged.
//!
//! Flow syntax with a TypeScript equivalent becomes that node. Syntax only
//! Flow has becomes the TypeScript Grats should read it as:
//!
//! - `?T` becomes `T | null | undefined`.
//! - `$ReadOnlyArray<T>` becomes `ReadonlyArray<T>`.
//! - `mixed` becomes `unknown`, and `empty` becomes `never`.
//! - Exact and inexact object types become type literals, and an object type
//!   with spreads becomes the intersection of the spread types and the rest.
//! - An opaque type becomes a type alias of its underlying type.
//! - Enum members without initializers get their names as their values, as
//!   in Flow's string enums.
//! - A `+` variance sigil becomes `readonly`.
//!
//! Spans are UTF-8 offsets into the Flow source, so diagnostics, fixes and
//! `grats locate` point at the Flow code. Only what Grats reads is converted:
//! function bodies are left empty, and other syntax Grats can't use becomes a
//! placeholder with the same span (an empty statement, a `this` expression,
//! an `any` type or a string key), so that Grats reports it where it is.
//! Class and type members Grats can't use are left out; a tag on one is
//! still reported, as a tag on no declaration.

mod expressions;
mod statements;
mod types;

use std::thread;

use flow_parser::ast as flow;
use flow_parser::loc::{Loc, Position};
use flow_parser::source_location::SourceLocationTable;
use flow_parser::token::TokenKind;
use flow_parser::{PERMISSIVE_PARSE_OPTIONS, TokenSinkResult, parse_program_without_file};
use oxc_allocator::{Allocator, ArenaVec, GetAllocator};
use oxc_ast::ast::*;
use oxc_ast::builder::{AstBuilder, GetAstBuilder};
use oxc_ast::{Comment, CommentKind};
use oxc_parser::{Kind, Token};
use oxc_span::{SourceType, Span};

/// A Flow file, converted to oxc's AST.
pub struct Parsed<'a> {
    pub program: Program<'a>,
    /// The file's tokens, in order, without comments. Keywords have their
    /// kinds, and other tokens are `Kind::Ident`.
    pub tokens: Vec<Token>,
    pub errors: Vec<SyntaxError>,
}

pub struct SyntaxError {
    pub span: Span,
    pub message: String,
}

/// Flow's parser recurses as deeply as the source nests, so it runs on a
/// thread with the stack size of Flow's own workers.
const PARSER_STACK_SIZE: usize = 32 * 1024 * 1024;

/// What Flow's parser produced: the program, its syntax errors, and its
/// tokens' locations.
struct FlowParse {
    program: flow::Program<Loc, Loc>,
    errors: Vec<(Loc, String)>,
    tokens: Vec<(Position, Position)>,
}

/// Parses `source_text` as Flow, and converts it into oxc's AST.
pub fn parse<'a>(allocator: &'a Allocator, source_text: &'a str) -> Parsed<'a> {
    let parse = || parse_flow(source_text);
    // Threads aren't available on every target, such as WebAssembly, where
    // the parser runs on the current thread instead.
    let flow = thread::scope(|scope| {
        thread::Builder::new()
            .stack_size(PARSER_STACK_SIZE)
            .spawn_scoped(scope, parse)
            .map(|parser| {
                parser
                    .join()
                    .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
            })
            .ok()
    })
    .unwrap_or_else(parse);

    let converter = Converter::new(allocator, source_text);
    let program = converter.program(&flow.program);
    let mut tokens: Vec<Token> = flow
        .tokens
        .iter()
        .map(|&(start, end)| {
            let span = Span::new(converter.offset(start), converter.offset(end));
            let mut token = Token::default();
            token.set_span(span);
            token.set_kind(Kind::match_keyword(span.source_text(source_text)));
            token
        })
        .collect();
    // Flow's lexer may look at a token more than once.
    tokens.sort_by_key(|token| (token.start(), token.end()));
    tokens.dedup_by_key(|token| (token.start(), token.end()));
    let errors = flow
        .errors
        .iter()
        .map(|(loc, message)| SyntaxError {
            span: converter.span(loc),
            message: message.clone(),
        })
        .collect();
    Parsed {
        program,
        tokens,
        errors,
    }
}

fn parse_flow(source_text: &str) -> FlowParse {
    let mut tokens = Vec::new();
    let mut sink = |token: TokenSinkResult| {
        if !matches!(
            token.token_kind,
            TokenKind::TEof | TokenKind::TInterpreter(..)
        ) {
            tokens.push((token.token_loc.start, token.token_loc.end));
        }
    };
    let mut options = PERMISSIVE_PARSE_OPTIONS;
    // Types in comments are comments to Grats, which reads docblocks.
    options.enable_types_in_comments = false;
    let (program, errors) =
        parse_program_without_file(false, Some(&mut sink), Some(options), Ok(source_text));
    let errors = errors
        .into_iter()
        .map(|(loc, error)| (loc, error.to_string()))
        .collect();
    FlowParse {
        program,
        errors,
        tokens,
    }
}

/// Builds oxc nodes from Flow's, in the allocator Grats parses files into.
pub(crate) struct Converter<'a> {
    builder: AstBuilder<'a>,
    source_text: &'a str,
    locations: SourceLocationTable<'a>,
}

impl<'a> GetAstBuilder<'a> for Converter<'a> {
    type Builder = AstBuilder<'a>;

    fn builder(&self) -> &AstBuilder<'a> {
        &self.builder
    }
}

impl<'a> GetAllocator<'a> for Converter<'a> {
    fn allocator(&self) -> &'a Allocator {
        self.builder.allocator()
    }
}

impl<'a> Converter<'a> {
    fn new(allocator: &'a Allocator, source_text: &'a str) -> Self {
        Converter {
            builder: AstBuilder::new(allocator),
            source_text,
            locations: SourceLocationTable::new(source_text),
        }
    }

    /// The UTF-8 offset of a Flow position. Flow's empty location, which
    /// has no line, is at the start.
    fn offset(&self, position: Position) -> u32 {
        self.locations
            .byte_offset_at_position(position)
            .unwrap_or(0) as u32
    }

    pub(crate) fn span(&self, loc: &Loc) -> Span {
        Span::new(self.offset(loc.start), self.offset(loc.end))
    }

    pub(crate) fn ident(&self, name: &str) -> Ident<'a> {
        Ident::from_str_in(name, self)
    }

    pub(crate) fn str(&self, value: &str) -> Str<'a> {
        Str::from_str_in(value, self)
    }

    pub(crate) fn vec<T>(&self, items: impl IntoIterator<Item = T>) -> ArenaVec<'a, T> {
        ArenaVec::from_iter_in(items, self)
    }

    fn program(&self, program: &flow::Program<Loc, Loc>) -> Program<'a> {
        let hashbang = program
            .interpreter
            .as_ref()
            .map(|(loc, value)| Hashbang::new(self.span(loc), self.str(value), self));
        // TypeScript to oxc, since that's whose nodes it has.
        Program::new(
            Span::new(0, self.source_text.len() as u32),
            SourceType::ts(),
            self.source_text,
            self.comments(&program.all_comments),
            hashbang,
            self.vec([]),
            self.statements(&program.statements),
            self,
        )
    }

    /// The comments, in order, which is all Grats reads of them: their spans
    /// include their delimiters, and whether they're line comments.
    fn comments(&self, comments: &[flow::Comment<Loc>]) -> ArenaVec<'a, Comment> {
        let mut converted: Vec<Comment> = comments
            .iter()
            .map(|comment| {
                let span = self.span(&comment.loc);
                let kind = match comment.kind {
                    flow::CommentKind::Line => CommentKind::Line,
                    flow::CommentKind::Block => CommentKind::MultiLineBlock,
                };
                Comment::new(span.start, span.end, kind)
            })
            .collect();
        converted.sort_by_key(|comment| comment.span.start);
        converted.dedup_by_key(|comment| comment.span.start);
        self.vec(converted)
    }
}

#[cfg(test)]
mod tests;
