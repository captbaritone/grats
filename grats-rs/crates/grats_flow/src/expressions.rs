//! Expressions. Grats reads few of them: the literals of defaults, arrow
//! functions, and `as` and `satisfies` expressions. The rest become
//! placeholders.

use flow_parser::ast as flow;
use flow_parser::ast::expression::{self as ex, ExpressionInner as E};
use flow_parser::loc::Loc;
use oxc_ast::ast::*;
use oxc_span::Span;
use oxc_syntax::number::NumberBase;

use crate::Converter;

type L = Loc;

impl<'a> Converter<'a> {
    pub(crate) fn expression(&self, expression: &ex::Expression<L, L>) -> Expression<'a> {
        let span = self.span(expression.loc());
        match &*expression.0 {
            E::StringLiteral { inner, .. } => {
                Expression::new_string_literal(span, self.str(&inner.value), None, self)
            }
            // Grats reads a number's value, not how it's written.
            E::NumberLiteral { inner, .. } => {
                Expression::new_numeric_literal(span, inner.value, None, NumberBase::Decimal, self)
            }
            E::BooleanLiteral { inner, .. } => {
                Expression::new_boolean_literal(span, inner.value, self)
            }
            E::NullLiteral { .. } => Expression::new_null_literal(span, self),
            E::Identifier { inner, .. } => {
                Expression::new_identifier(span, self.ident(&inner.name), self)
            }
            E::This { .. } => Expression::new_this_expression(span, self),
            E::TemplateLiteral { inner, .. } => {
                let quasis = inner.quasis.iter().map(|quasi| {
                    TemplateElement::new(
                        self.span(&quasi.loc),
                        TemplateElementValue {
                            raw: self.str(&quasi.value.raw),
                            cooked: Some(self.str(&quasi.value.cooked)),
                        },
                        quasi.tail,
                        self,
                    )
                });
                Expression::new_template_literal(
                    span,
                    self.vec(quasis),
                    self.vec(
                        inner
                            .expressions
                            .iter()
                            .map(|expression| self.expression(expression)),
                    ),
                    self,
                )
            }
            E::Array { inner, .. } => {
                let elements = inner.elements.iter().map(|element| match element {
                    ex::ArrayElement::Expression(expression) => {
                        ArrayExpressionElement::from(self.expression(expression))
                    }
                    ex::ArrayElement::Spread(spread) => ArrayExpressionElement::new_spread_element(
                        self.span(&spread.loc),
                        self.expression(&spread.argument),
                        self,
                    ),
                    ex::ArrayElement::Hole(loc) => {
                        ArrayExpressionElement::new_elision(self.span(loc), self)
                    }
                });
                Expression::new_array_expression(span, self.vec(elements), self)
            }
            E::Object { inner, .. } => Expression::new_object_expression(
                span,
                self.vec(
                    inner
                        .properties
                        .iter()
                        .map(|property| self.object_property(property)),
                ),
                self,
            ),
            E::Member { inner, .. } => self.member(span, inner, false),
            E::OptionalMember { inner, .. } => self.member(
                span,
                &inner.member,
                matches!(inner.optional, ex::OptionalMemberKind::Optional),
            ),
            // A field can be an exported arrow function.
            E::ArrowFunction { inner, .. } => Expression::new_arrow_function_expression(
                span,
                inner.async_,
                inner
                    .tparams
                    .as_ref()
                    .map(|params| self.type_parameters(params)),
                self.formal_parameters(&inner.params, FormalParameterKind::ArrowFormalParameters),
                self.return_type(&inner.return_),
                ArrowFunctionBody::FunctionBody(self.empty_body(&inner.body)),
                self,
            ),
            E::AsExpression { inner, .. } => Expression::new_ts_as_expression(
                span,
                self.expression(&inner.expression),
                self.ts_type(&inner.annot.annotation),
                self,
            ),
            // `(x: T)` asserts like `x as T`.
            E::TypeCast { inner, .. } => Expression::new_ts_as_expression(
                span,
                self.expression(&inner.expression),
                self.ts_type(&inner.annot.annotation),
                self,
            ),
            E::AsConstExpression { inner, .. } => {
                let r#const = Span::new(span.end.saturating_sub("const".len() as u32), span.end);
                Expression::new_ts_as_expression(
                    span,
                    self.expression(&inner.expression),
                    TSType::new_ts_type_reference(
                        r#const,
                        TSTypeName::new_identifier_reference(r#const, self.ident("const"), self),
                        None,
                        self,
                    ),
                    self,
                )
            }
            E::TSSatisfies { inner, .. } => Expression::new_ts_satisfies_expression(
                span,
                self.expression(&inner.expression),
                self.ts_type(&inner.annot.annotation),
                self,
            ),
            _ => self.placeholder_expression(span),
        }
    }

    /// Stands in for an expression Grats doesn't read. Grats rejects it
    /// wherever it needs a literal, at the expression's span.
    pub(crate) fn placeholder_expression(&self, span: Span) -> Expression<'a> {
        Expression::new_this_expression(span, self)
    }

    fn member(&self, span: Span, member: &ex::Member<L, L>, optional: bool) -> Expression<'a> {
        let object = self.expression(&member.object);
        match &member.property {
            ex::member::Property::PropertyIdentifier(id) => {
                Expression::new_static_member_expression(
                    span,
                    object,
                    IdentifierName::new(self.span(&id.loc), self.ident(&id.name), self),
                    optional,
                    self,
                )
            }
            ex::member::Property::PropertyPrivateName(name) => {
                Expression::new_private_field_expression(
                    span,
                    object,
                    PrivateIdentifier::new(self.span(&name.loc), self.ident(&name.name), self),
                    optional,
                    self,
                )
            }
            ex::member::Property::PropertyExpression(_) => self.placeholder_expression(span),
        }
    }

    fn object_property(&self, property: &ex::object::Property<L, L>) -> ObjectPropertyKind<'a> {
        use ex::object::NormalProperty as N;
        let (loc, key, kind, value, method, shorthand) = match property {
            ex::object::Property::SpreadProperty(spread) => {
                return ObjectPropertyKind::new_spread_property(
                    self.span(&spread.loc),
                    self.expression(&spread.argument),
                    self,
                );
            }
            ex::object::Property::NormalProperty(N::Init {
                loc,
                key,
                value,
                shorthand,
            }) => (
                loc,
                key,
                PropertyKind::Init,
                self.expression(value),
                false,
                *shorthand,
            ),
            // Grats reads no function's value, so these keep their keys and
            // kinds for its errors.
            ex::object::Property::NormalProperty(N::Method { loc, key, value }) => (
                loc,
                key,
                PropertyKind::Init,
                self.placeholder_expression(self.span(&value.0)),
                true,
                false,
            ),
            ex::object::Property::NormalProperty(N::Get {
                loc, key, value, ..
            }) => (
                loc,
                key,
                PropertyKind::Get,
                self.placeholder_expression(self.span(&value.0)),
                false,
                false,
            ),
            ex::object::Property::NormalProperty(N::Set {
                loc, key, value, ..
            }) => (
                loc,
                key,
                PropertyKind::Set,
                self.placeholder_expression(self.span(&value.0)),
                false,
                false,
            ),
        };
        let (key, computed) = self.object_key(key);
        ObjectPropertyKind::new_object_property(
            self.span(loc),
            kind,
            key,
            value,
            method,
            shorthand,
            computed,
            self,
        )
    }

    /// The key of an object member, and whether it's computed.
    pub(crate) fn object_key(&self, key: &ex::object::Key<L, L>) -> (PropertyKey<'a>, bool) {
        use ex::object::Key as K;
        match key {
            K::Identifier(id) => (
                PropertyKey::new_static_identifier(self.span(&id.loc), self.ident(&id.name), self),
                false,
            ),
            K::Computed(key) => (PropertyKey::from(self.expression(&key.expression)), true),
            K::StringLiteral((loc, _))
            | K::NumberLiteral((loc, _))
            | K::BigIntLiteral((loc, _))
            | K::PrivateName(flow::PrivateName { loc, .. }) => {
                (self.placeholder_key(self.span(loc)), false)
            }
        }
    }

    /// Stands in for a key which isn't an identifier: Grats reads only
    /// identifiers, and reports any other key at its span.
    pub(crate) fn placeholder_key(&self, span: Span) -> PropertyKey<'a> {
        PropertyKey::new_string_literal(
            span,
            self.str(span.source_text(self.source_text)),
            None,
            self,
        )
    }
}
