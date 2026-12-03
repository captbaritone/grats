//! Type annotations.

use flow_parser::ast::types::{self as ty, TypeInner as T};
use flow_parser::loc::Loc;
use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::*;
use oxc_span::Span;
use oxc_syntax::number::NumberBase;

use crate::Converter;
use crate::statements::is_readonly;

type L = Loc;

/// The members of a union or intersection type, of which there are at least
/// two.
type Members = (ty::Type<L, L>, ty::Type<L, L>, Vec<ty::Type<L, L>>);

/// The parts of a function's signature, as oxc keeps them.
pub(crate) type SignatureParts<'a> = (
    Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>>,
    Option<ArenaBox<'a, TSThisParameter<'a>>>,
    ArenaBox<'a, FormalParameters<'a>>,
    Option<ArenaBox<'a, TSTypeAnnotation<'a>>>,
);

impl<'a> Converter<'a> {
    pub(crate) fn ts_type(&self, r#type: &ty::Type<L, L>) -> TSType<'a> {
        let span = self.span(r#type.loc());
        match &*r#type.0 {
            T::Any { .. } => TSType::new_ts_any_keyword(span, self),
            T::Mixed { .. } | T::Unknown { .. } => TSType::new_ts_unknown_keyword(span, self),
            T::Empty { .. } | T::Never { .. } => TSType::new_ts_never_keyword(span, self),
            T::Void { .. } => TSType::new_ts_void_keyword(span, self),
            T::Null { .. } => TSType::new_ts_null_keyword(span, self),
            T::Undefined { .. } => TSType::new_ts_undefined_keyword(span, self),
            T::Number { .. } => TSType::new_ts_number_keyword(span, self),
            T::BigInt { .. } => TSType::new_ts_big_int_keyword(span, self),
            T::String { .. } => TSType::new_ts_string_keyword(span, self),
            T::Boolean { .. } => TSType::new_ts_boolean_keyword(span, self),
            T::Symbol { .. } => TSType::new_ts_symbol_keyword(span, self),
            // `?T` is `T | null | undefined`, whose `null` and `undefined` are
            // the `?`.
            T::Nullable { inner, .. } => {
                let question = Span::sized(span.start, 1);
                TSType::new_ts_union_type(
                    span,
                    self.vec([
                        self.ts_type(&inner.argument),
                        TSType::new_ts_null_keyword(question, self),
                        TSType::new_ts_undefined_keyword(question, self),
                    ]),
                    self,
                )
            }
            T::Object { inner, .. } => self.object_type(span, inner),
            T::Interface { inner, .. } => {
                TSType::new_ts_type_literal(span, self.signatures(&inner.body.1), self)
            }
            T::Array { inner, .. } => {
                TSType::new_ts_array_type(span, self.ts_type(&inner.argument), self)
            }
            T::Generic { inner, .. } => match &inner.id {
                ty::generic::Identifier::ImportTypeAnnot(_) => self.placeholder_type(span),
                id => TSType::new_ts_type_reference(
                    span,
                    self.generic_type_name(id),
                    inner.targs.as_ref().map(|args| self.type_arguments(args)),
                    self,
                ),
            },
            T::IndexedAccess { inner, .. } => self.indexed_access(span, inner),
            T::OptionalIndexedAccess { inner, .. } => {
                self.indexed_access(span, &inner.indexed_access)
            }
            T::Union { inner, .. } => {
                TSType::new_ts_union_type(span, self.types(&inner.types), self)
            }
            T::Intersection { inner, .. } => {
                TSType::new_ts_intersection_type(span, self.types(&inner.types), self)
            }
            // Enums can be derived from `typeof` an object.
            T::Typeof { inner, .. } => match &inner.argument {
                ty::typeof_::Target::Unqualified(id) => TSType::new_ts_type_query(
                    span,
                    TSTypeQueryExprName::new_identifier_reference(
                        self.span(&id.loc),
                        self.ident(&id.name),
                        self,
                    ),
                    inner.targs.as_ref().map(|args| self.type_arguments(args)),
                    self,
                ),
                _ => self.placeholder_type(span),
            },
            T::Keyof { inner, .. } => TSType::new_ts_type_operator_type(
                span,
                TSTypeOperatorOperator::Keyof,
                self.ts_type(&inner.argument),
                self,
            ),
            T::ReadOnly { inner, .. } => TSType::new_ts_type_operator_type(
                span,
                TSTypeOperatorOperator::Readonly,
                self.ts_type(&inner.argument),
                self,
            ),
            T::StringLiteral { literal, .. } => TSType::new_ts_literal_type(
                span,
                TSLiteral::new_string_literal(span, self.str(&literal.value), None, self),
                self,
            ),
            // Only rejected, as an ambiguous number, so its value is enough.
            T::NumberLiteral { literal, .. } => TSType::new_ts_literal_type(
                span,
                TSLiteral::new_numeric_literal(
                    span,
                    literal.value,
                    None,
                    NumberBase::Decimal,
                    self,
                ),
                self,
            ),
            T::BooleanLiteral { literal, .. } => TSType::new_ts_literal_type(
                span,
                TSLiteral::new_boolean_literal(span, literal.value, self),
                self,
            ),
            _ => self.placeholder_type(span),
        }
    }

    /// Stands in for a type Grats can't use. Grats special-cases no use of
    /// `any`, so it reports it wherever it needs a type it can use.
    fn placeholder_type(&self, span: Span) -> TSType<'a> {
        TSType::new_ts_any_keyword(span, self)
    }

    fn types(&self, (first, second, rest): &Members) -> ArenaVec<'a, TSType<'a>> {
        self.vec(
            [first, second]
                .into_iter()
                .chain(rest)
                .map(|r#type| self.ts_type(r#type)),
        )
    }

    fn indexed_access(&self, span: Span, access: &ty::IndexedAccess<L, L>) -> TSType<'a> {
        TSType::new_ts_indexed_access_type(
            span,
            self.ts_type(&access.object),
            self.ts_type(&access.index),
            self,
        )
    }

    /// The name of a generic type, with Flow's names for types which
    /// TypeScript names differently translated.
    pub(crate) fn generic_type_name(&self, id: &ty::generic::Identifier<L, L>) -> TSTypeName<'a> {
        match id {
            ty::generic::Identifier::Unqualified(id) => TSTypeName::new_identifier_reference(
                self.span(&id.loc),
                self.ident(typescript_name(&id.name)),
                self,
            ),
            ty::generic::Identifier::Qualified(qualified) => TSTypeName::new_qualified_name(
                self.span(&qualified.loc),
                self.generic_type_name(&qualified.qualification),
                IdentifierName::new(
                    self.span(&qualified.id.loc),
                    self.ident(&qualified.id.name),
                    self,
                ),
                self,
            ),
            // Not a name Grats can follow.
            ty::generic::Identifier::ImportTypeAnnot(import) => {
                TSTypeName::new_identifier_reference(
                    self.span(&import.loc),
                    self.ident("import"),
                    self,
                )
            }
        }
    }

    /// An object type, as a type literal, or with spreads, as the
    /// intersection of the spread types and a type literal of the rest.
    fn object_type(&self, span: Span, object: &ty::Object<L, L>) -> TSType<'a> {
        let mut spreads: Vec<TSType<'a>> = object
            .properties
            .iter()
            .filter_map(|property| match property {
                ty::object::Property::SpreadProperty(spread) => {
                    Some(self.ts_type(&spread.argument))
                }
                _ => None,
            })
            .collect();
        let literal = TSType::new_ts_type_literal(span, self.signatures(object), self);
        if spreads.is_empty() {
            return literal;
        }
        spreads.push(literal);
        TSType::new_ts_intersection_type(span, self.vec(spreads), self)
    }

    /// The members of an object type, other than spreads.
    pub(crate) fn signatures(&self, object: &ty::Object<L, L>) -> ArenaVec<'a, TSSignature<'a>> {
        self.vec(
            object
                .properties
                .iter()
                .filter_map(|property| self.signature(property)),
        )
    }

    fn signature(&self, property: &ty::object::Property<L, L>) -> Option<TSSignature<'a>> {
        use ty::object::{Property as P, PropertyValue as V};
        Some(match property {
            P::NormalProperty(property) => {
                let span = self.span(&property.loc);
                let (key, computed) = self.object_key(&property.key);
                match &property.value {
                    V::Init(Some(value)) if property.method => match &*value.0 {
                        T::Function { inner, .. } => self.method_signature(
                            span,
                            key,
                            computed,
                            property.optional,
                            TSMethodSignatureKind::Method,
                            inner,
                        ),
                        _ => TSSignature::new_ts_property_signature(
                            span,
                            computed,
                            property.optional,
                            is_readonly(property.variance.as_ref()),
                            key,
                            Some(self.type_annotation(value)),
                            self,
                        ),
                    },
                    V::Init(value) => TSSignature::new_ts_property_signature(
                        span,
                        computed,
                        property.optional,
                        is_readonly(property.variance.as_ref()),
                        key,
                        value.as_ref().map(|value| self.type_annotation(value)),
                        self,
                    ),
                    V::Get(_, function) => self.method_signature(
                        span,
                        key,
                        computed,
                        false,
                        TSMethodSignatureKind::Get,
                        function,
                    ),
                    V::Set(_, function) => self.method_signature(
                        span,
                        key,
                        computed,
                        false,
                        TSMethodSignatureKind::Set,
                        function,
                    ),
                }
            }
            // Grats reads neither these nor index or call signatures.
            P::SpreadProperty(_)
            | P::Indexer(_)
            | P::CallProperty(_)
            | P::InternalSlot(_)
            | P::MappedType(_)
            | P::PrivateField(_) => return None,
        })
    }

    fn method_signature(
        &self,
        span: Span,
        key: PropertyKey<'a>,
        computed: bool,
        optional: bool,
        kind: TSMethodSignatureKind,
        function: &ty::Function<L, L>,
    ) -> TSSignature<'a> {
        let (type_parameters, this_param, params, return_type) = self.function_type_parts(function);
        TSSignature::new_ts_method_signature(
            span,
            key,
            computed,
            optional,
            kind,
            type_parameters,
            this_param,
            params,
            return_type,
            self,
        )
    }

    /// The signature of a function type. Flow's parameters needn't be
    /// named, and those which aren't are named for their position.
    pub(crate) fn function_type_parts(&self, function: &ty::Function<L, L>) -> SignatureParts<'a> {
        let params = &function.params;
        let items = params
            .params
            .iter()
            .enumerate()
            .map(|(index, param)| {
                let (pattern, type_annotation, optional) = self.function_type_param(index, param);
                FormalParameter::new(
                    self.span(&param.loc),
                    self.vec([]),
                    pattern,
                    type_annotation,
                    None,
                    optional,
                    None,
                    false,
                    false,
                    self,
                )
            })
            .collect::<Vec<_>>();
        let rest = params.rest.as_ref().map(|rest| {
            let span = self.span(&rest.loc);
            let (pattern, type_annotation, _) =
                self.function_type_param(items.len(), &rest.argument);
            FormalParameterRest::boxed(
                span,
                self.vec([]),
                BindingRestElement::new(span, pattern, self),
                type_annotation,
                self,
            )
        });
        let return_type = match &function.return_ {
            ty::function::ReturnAnnotation::Missing(_) => None,
            ty::function::ReturnAnnotation::Available(annotation) => {
                Some(self.annotation(annotation))
            }
            ty::function::ReturnAnnotation::TypeGuard(guard) => {
                Some(self.placeholder_annotation(self.span(&guard.loc)))
            }
        };
        (
            function
                .tparams
                .as_ref()
                .map(|params| self.type_parameters(params)),
            params
                .this
                .as_ref()
                .map(|this| self.this_parameter(&this.loc, &this.annot)),
            FormalParameters::boxed(
                self.span(&params.loc),
                FormalParameterKind::Signature,
                self.vec(items),
                rest,
                self,
            ),
            return_type,
        )
    }

    fn function_type_param(
        &self,
        index: usize,
        param: &ty::function::Param<L, L>,
    ) -> (
        BindingPattern<'a>,
        Option<ArenaBox<'a, TSTypeAnnotation<'a>>>,
        bool,
    ) {
        match &param.param {
            ty::function::ParamKind::Anonymous(r#type) => {
                let span = self.span(r#type.loc());
                (
                    BindingPattern::new_binding_identifier(
                        Span::empty(span.start),
                        self.ident(&format!("_{index}")),
                        self,
                    ),
                    Some(self.type_annotation(r#type)),
                    false,
                )
            }
            ty::function::ParamKind::Labeled {
                name,
                annot,
                optional,
            } => (
                BindingPattern::new_binding_identifier(
                    self.span(&name.loc),
                    self.ident(&name.name),
                    self,
                ),
                Some(self.type_annotation(annot)),
                *optional,
            ),
            ty::function::ParamKind::Destructuring(pattern) => self.binding_pattern(pattern),
        }
    }

    pub(crate) fn type_parameters(
        &self,
        params: &ty::TypeParams<L, L>,
    ) -> ArenaBox<'a, TSTypeParameterDeclaration<'a>> {
        TSTypeParameterDeclaration::boxed(
            self.span(&params.loc),
            self.vec(params.params.iter().map(|param| self.type_parameter(param))),
            self,
        )
    }

    fn type_parameter(&self, param: &ty::TypeParam<L, L>) -> TSTypeParameter<'a> {
        let constraint = match &param.bound {
            ty::AnnotationOrHint::Available(annotation) => {
                Some(self.ts_type(&annotation.annotation))
            }
            ty::AnnotationOrHint::Missing(_) => None,
        };
        TSTypeParameter::new(
            self.span(&param.loc),
            self.binding(&param.name),
            constraint,
            param.default.as_ref().map(|default| self.ts_type(default)),
            false,
            false,
            param.const_.is_some(),
            self,
        )
    }

    pub(crate) fn type_arguments(
        &self,
        args: &ty::TypeArgs<L, L>,
    ) -> ArenaBox<'a, TSTypeParameterInstantiation<'a>> {
        TSTypeParameterInstantiation::boxed(
            self.span(&args.loc),
            self.vec(args.arguments.iter().map(|r#type| self.ts_type(r#type))),
            self,
        )
    }

    /// An annotation, whose span includes its colon.
    pub(crate) fn annotation(
        &self,
        annotation: &ty::Annotation<L, L>,
    ) -> ArenaBox<'a, TSTypeAnnotation<'a>> {
        TSTypeAnnotation::boxed(
            self.span(&annotation.loc),
            self.ts_type(&annotation.annotation),
            self,
        )
    }

    pub(crate) fn annotation_or_hint(
        &self,
        annotation: &ty::AnnotationOrHint<L, L>,
    ) -> Option<ArenaBox<'a, TSTypeAnnotation<'a>>> {
        match annotation {
            ty::AnnotationOrHint::Available(annotation) => Some(self.annotation(annotation)),
            ty::AnnotationOrHint::Missing(_) => None,
        }
    }

    /// An annotation of a type which Flow keeps without its colon. Grats
    /// reads only the type's span, not the annotation's.
    pub(crate) fn type_annotation(
        &self,
        r#type: &ty::Type<L, L>,
    ) -> ArenaBox<'a, TSTypeAnnotation<'a>> {
        TSTypeAnnotation::boxed(self.span(r#type.loc()), self.ts_type(r#type), self)
    }

    /// An annotation of a type Grats can't use.
    pub(crate) fn placeholder_annotation(&self, span: Span) -> ArenaBox<'a, TSTypeAnnotation<'a>> {
        TSTypeAnnotation::boxed(span, self.placeholder_type(span), self)
    }
}

/// The TypeScript name of a Flow type which TypeScript names differently.
fn typescript_name(name: &str) -> &str {
    match name {
        "$ReadOnlyArray" => "ReadonlyArray",
        _ => name,
    }
}
