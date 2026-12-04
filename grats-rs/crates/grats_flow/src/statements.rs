//! Statements and declarations, functions, classes and patterns.

use flow_parser::ast as flow;
use flow_parser::ast::statement::{self as st, StatementInner as S};
use flow_parser::loc::Loc;
use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};

use crate::Converter;

type L = Loc;

impl<'a> Converter<'a> {
    pub(crate) fn statements(
        &self,
        statements: &[st::Statement<L, L>],
    ) -> ArenaVec<'a, Statement<'a>> {
        self.vec(statements.iter().map(|statement| self.statement(statement)))
    }

    fn statement(&self, statement: &st::Statement<L, L>) -> Statement<'a> {
        if let Some(declaration) = self.declaration(statement) {
            return Statement::from(declaration);
        }
        let span = self.span(statement.loc());
        match &*statement.0 {
            S::ImportDeclaration { inner, .. } => self.import_declaration(span, inner),
            S::ExportNamedDeclaration { inner, .. } => {
                if let Some(declaration) = &inner.declaration {
                    return self.export_declaration(span, self.declaration(declaration));
                }
                self.export_specifiers(
                    span,
                    inner.specifiers.as_ref(),
                    inner.source.as_ref(),
                    export_kind(&inner.export_kind),
                )
            }
            S::ExportDefaultDeclaration { inner, .. } => {
                self.export_default_declaration(span, &inner.declaration)
            }
            // Including `declare export`, `declare class` and `declare
            // function`, which only appear in library definitions.
            _ => self.placeholder_statement(span),
        }
    }

    /// Stands in for a statement Grats can't read, so that comments attach
    /// to it, as they would have to the statement.
    fn placeholder_statement(&self, span: Span) -> Statement<'a> {
        Statement::new_empty_statement(span, self)
    }

    /// The declaration a statement makes, if Grats can read it.
    fn declaration(&self, statement: &st::Statement<L, L>) -> Option<Declaration<'a>> {
        let span = self.span(statement.loc());
        Some(match &*statement.0 {
            S::VariableDeclaration { inner, .. } => Declaration::VariableDeclaration(
                self.variable_declaration(span, &inner.declarations, &inner.kind, false),
            ),
            S::DeclareVariable { inner, .. } => Declaration::VariableDeclaration(
                self.variable_declaration(span, &inner.declarations, &inner.kind, true),
            ),
            S::FunctionDeclaration { inner, .. } => Declaration::FunctionDeclaration(
                self.function(span, FunctionType::FunctionDeclaration, inner),
            ),
            S::ClassDeclaration { inner, .. } => {
                Declaration::ClassDeclaration(self.class(span, ClassType::ClassDeclaration, inner))
            }
            S::TypeAlias { inner, .. } => self.type_alias(span, inner, false),
            S::DeclareTypeAlias { inner, .. } => self.type_alias(span, inner, true),
            S::OpaqueType { inner, .. } => self.opaque_type(span, inner, false),
            S::DeclareOpaqueType { inner, .. } => self.opaque_type(span, inner, true),
            S::InterfaceDeclaration { inner, .. } => self.interface(span, inner, false),
            S::DeclareInterface { inner, .. } => self.interface(span, inner, true),
            S::EnumDeclaration { inner, .. } => self.enum_declaration(span, inner, false),
            S::DeclareEnum { inner, .. } => self.enum_declaration(span, inner, true),
            _ => return None,
        })
    }

    fn variable_declaration(
        &self,
        span: Span,
        declarators: &[st::variable::Declarator<L, L>],
        kind: &flow::VariableKind,
        declare: bool,
    ) -> ArenaBox<'a, VariableDeclaration<'a>> {
        let kind = match kind {
            flow::VariableKind::Var => VariableDeclarationKind::Var,
            flow::VariableKind::Let => VariableDeclarationKind::Let,
            flow::VariableKind::Const => VariableDeclarationKind::Const,
        };
        let declarators = declarators.iter().map(|declarator| {
            let (id, type_annotation, _) = self.binding_pattern(&declarator.id);
            VariableDeclarator::new(
                self.span(&declarator.loc),
                id,
                type_annotation,
                declarator.init.as_ref().map(|init| self.expression(init)),
                declarator.definite,
                self,
            )
        });
        VariableDeclaration::boxed(span, kind, self.vec(declarators), declare, self)
    }

    /// A function, whose body is left empty, since Grats never reads it.
    pub(crate) fn function(
        &self,
        span: Span,
        r#type: FunctionType,
        function: &flow::function::Function<L, L>,
    ) -> ArenaBox<'a, Function<'a>> {
        let parameter_kind = match r#type {
            FunctionType::FunctionDeclaration => FormalParameterKind::FormalParameter,
            _ => FormalParameterKind::UniqueFormalParameters,
        };
        Function::boxed(
            span,
            r#type,
            function.id.as_ref().map(|id| self.binding(id)),
            function.generator,
            function.async_,
            false,
            function
                .tparams
                .as_ref()
                .map(|params| self.type_parameters(params)),
            function
                .params
                .this_
                .as_ref()
                .map(|this| self.this_parameter(&this.loc, &this.annot)),
            self.formal_parameters(&function.params, parameter_kind),
            self.return_type(&function.return_),
            Some(self.empty_body(&function.body)),
            self,
        )
    }

    pub(crate) fn empty_body(
        &self,
        body: &flow::function::Body<L, L>,
    ) -> ArenaBox<'a, FunctionBody<'a>> {
        FunctionBody::boxed(self.body_span(body), self.vec([]), self.vec([]), self)
    }

    pub(crate) fn body_span(&self, body: &flow::function::Body<L, L>) -> Span {
        match body {
            flow::function::Body::BodyBlock((loc, _)) => self.span(loc),
            flow::function::Body::BodyExpression(expression) => self.span(expression.loc()),
        }
    }

    pub(crate) fn this_parameter(
        &self,
        loc: &L,
        annotation: &flow::types::Annotation<L, L>,
    ) -> ArenaBox<'a, TSThisParameter<'a>> {
        let span = self.span(loc);
        TSThisParameter::boxed(
            span,
            Span::sized(span.start, "this".len() as u32),
            Some(self.annotation(annotation)),
            self,
        )
    }

    pub(crate) fn formal_parameters(
        &self,
        params: &flow::function::Params<L, L>,
        kind: FormalParameterKind,
    ) -> ArenaBox<'a, FormalParameters<'a>> {
        let items = params.params.iter().map(|param| match param {
            flow::function::Param::RegularParam {
                loc,
                argument,
                default,
            } => {
                let (pattern, type_annotation, optional) = self.binding_pattern(argument);
                FormalParameter::new(
                    self.span(loc),
                    self.vec([]),
                    pattern,
                    type_annotation,
                    default
                        .as_ref()
                        .map(|default| ArenaBox::new_in(self.expression(default), self)),
                    optional,
                    None,
                    false,
                    false,
                    self,
                )
            }
            flow::function::Param::ParamProperty { loc, property } => {
                let (key, _) = self.object_key(&property.key);
                let name = match &key {
                    PropertyKey::StaticIdentifier(id) => id.name,
                    _ => self.ident("_"),
                };
                FormalParameter::new(
                    self.span(loc),
                    self.decorators(&property.decorators),
                    BindingPattern::new_binding_identifier(key.span(), name, self),
                    self.annotation_or_hint(&property.annot),
                    match &property.value {
                        flow::class::property::Value::Initialized(value) => {
                            Some(ArenaBox::new_in(self.expression(value), self))
                        }
                        _ => None,
                    },
                    property.optional,
                    accessibility(property.ts_accessibility.as_ref()),
                    is_readonly(property.variance.as_ref()),
                    property.override_,
                    self,
                )
            }
        });
        let rest = params.rest.as_ref().map(|rest| {
            let span = self.span(&rest.loc);
            let (pattern, type_annotation, _) = self.binding_pattern(&rest.argument);
            FormalParameterRest::boxed(
                span,
                self.vec([]),
                BindingRestElement::new(span, pattern, self),
                type_annotation,
                self,
            )
        });
        FormalParameters::boxed(self.span(&params.loc), kind, self.vec(items), rest, self)
    }

    pub(crate) fn return_type(
        &self,
        return_: &flow::function::ReturnAnnot<L, L>,
    ) -> Option<ArenaBox<'a, TSTypeAnnotation<'a>>> {
        match return_ {
            flow::function::ReturnAnnot::Missing(_) => None,
            flow::function::ReturnAnnot::Available(annotation) => Some(self.annotation(annotation)),
            flow::function::ReturnAnnot::TypeGuard(annotation) => {
                Some(self.placeholder_annotation(self.span(&annotation.loc)))
            }
        }
    }

    /// A pattern, its type annotation, and whether it's optional, since oxc
    /// keeps the last two on the parameter or declarator.
    pub(crate) fn binding_pattern(
        &self,
        pattern: &flow::pattern::Pattern<L, L>,
    ) -> (
        BindingPattern<'a>,
        Option<ArenaBox<'a, TSTypeAnnotation<'a>>>,
        bool,
    ) {
        use flow::pattern::Pattern as P;
        match pattern {
            P::Identifier { inner, .. } => (
                BindingPattern::new_binding_identifier(
                    self.span(&inner.name.loc),
                    self.ident(&inner.name.name),
                    self,
                ),
                self.annotation_or_hint(&inner.annot),
                inner.optional,
            ),
            // Grats reads an object pattern's keys and defaults, which are
            // those of arguments.
            P::Object { loc, inner } => {
                let properties = inner.properties.iter().filter_map(|property| {
                    let flow::pattern::object::Property::NormalProperty(property) = property else {
                        return None;
                    };
                    let (key, computed) = self.pattern_key(&property.key);
                    let value = self.with_default(
                        self.binding_pattern(&property.pattern).0,
                        property.default.as_ref(),
                    );
                    Some(BindingProperty::new(
                        self.span(&property.loc),
                        key,
                        value,
                        property.shorthand,
                        computed,
                        self,
                    ))
                });
                (
                    BindingPattern::new_object_pattern(
                        self.span(loc),
                        self.vec(properties),
                        None,
                        self,
                    ),
                    self.annotation_or_hint(&inner.annot),
                    inner.optional,
                )
            }
            P::Array { loc, inner } => (
                BindingPattern::new_array_pattern(self.span(loc), self.vec([]), None, self),
                self.annotation_or_hint(&inner.annot),
                inner.optional,
            ),
            // Only assignments have expression patterns, and Grats doesn't
            // read those.
            P::Expression { loc, .. } => (
                BindingPattern::new_binding_identifier(self.span(loc), self.ident("_"), self),
                None,
                false,
            ),
        }
    }

    fn with_default(
        &self,
        pattern: BindingPattern<'a>,
        default: Option<&flow::expression::Expression<L, L>>,
    ) -> BindingPattern<'a> {
        match default {
            Some(default) => {
                let span = Span::new(pattern.span().start, self.span(default.loc()).end);
                BindingPattern::new_assignment_pattern(
                    span,
                    pattern,
                    self.expression(default),
                    self,
                )
            }
            None => pattern,
        }
    }

    fn pattern_key(&self, key: &flow::pattern::object::Key<L, L>) -> (PropertyKey<'a>, bool) {
        use flow::pattern::object::Key as K;
        match key {
            K::Identifier(id) => (
                PropertyKey::new_static_identifier(self.span(&id.loc), self.ident(&id.name), self),
                false,
            ),
            K::Computed(key) => (PropertyKey::from(self.expression(&key.expression)), true),
            K::StringLiteral((loc, _))
            | K::NumberLiteral((loc, _))
            | K::BigIntLiteral((loc, _)) => (self.placeholder_key(self.span(loc)), false),
        }
    }

    /// A class, without the class it extends, since Grats reads only the
    /// interfaces it implements.
    pub(crate) fn class(
        &self,
        span: Span,
        r#type: ClassType,
        class: &flow::class::Class<L, L>,
    ) -> ArenaBox<'a, Class<'a>> {
        let elements = class
            .body
            .body
            .iter()
            .filter_map(|element| self.class_element(element));
        Class::boxed(
            span,
            r#type,
            self.decorators(&class.class_decorators),
            class.id.as_ref().map(|id| self.binding(id)),
            class
                .tparams
                .as_ref()
                .map(|params| self.type_parameters(params)),
            None,
            self.implements(class.implements.as_ref()),
            ClassBody::boxed(self.span(&class.body.loc), self.vec(elements), self),
            class.abstract_,
            false,
            self,
        )
    }

    fn class_element(&self, element: &flow::class::BodyElement<L, L>) -> Option<ClassElement<'a>> {
        use flow::class::BodyElement as E;
        Some(match element {
            E::Method(method) => {
                let (key, computed) = self.object_key(&method.key);
                let (function_loc, function) = &method.value;
                ClassElement::new_method_definition(
                    self.span(&method.loc),
                    MethodDefinitionType::MethodDefinition,
                    self.decorators(&method.decorators),
                    key,
                    self.function(
                        self.span(function_loc),
                        FunctionType::FunctionExpression,
                        function,
                    ),
                    method_kind(&method.kind),
                    computed,
                    method.static_,
                    method.override_,
                    false,
                    accessibility(method.ts_accessibility.as_ref()),
                    self,
                )
            }
            E::Property(property) => {
                let (key, computed) = self.object_key(&property.key);
                let (value, declare) = self.property_value(&property.value);
                ClassElement::new_property_definition(
                    self.span(&property.loc),
                    PropertyDefinitionType::PropertyDefinition,
                    self.decorators(&property.decorators),
                    key,
                    self.annotation_or_hint(&property.annot),
                    value,
                    computed,
                    property.static_,
                    declare,
                    property.override_,
                    property.optional,
                    property.definite,
                    is_readonly(property.variance.as_ref()),
                    accessibility(property.ts_accessibility.as_ref()),
                    self,
                )
            }
            E::AbstractMethod(method) => {
                let (key, computed) = self.object_key(&method.key);
                let (loc, function) = &method.annot;
                ClassElement::MethodDefinition(MethodDefinition::boxed(
                    self.span(&method.loc),
                    MethodDefinitionType::TSAbstractMethodDefinition,
                    self.vec([]),
                    key,
                    self.function_from_type(self.span(loc), function),
                    MethodDefinitionKind::Method,
                    computed,
                    false,
                    method.override_,
                    false,
                    accessibility(method.ts_accessibility.as_ref()),
                    self,
                ))
            }
            E::AbstractProperty(property) => {
                let (key, computed) = self.object_key(&property.key);
                ClassElement::new_property_definition(
                    self.span(&property.loc),
                    PropertyDefinitionType::TSAbstractPropertyDefinition,
                    self.vec([]),
                    key,
                    self.annotation_or_hint(&property.annot),
                    None,
                    computed,
                    false,
                    false,
                    property.override_,
                    false,
                    false,
                    is_readonly(property.variance.as_ref()),
                    accessibility(property.ts_accessibility.as_ref()),
                    self,
                )
            }
            // Private fields, `declare` methods, index signatures and static
            // blocks, which Grats doesn't read.
            _ => return None,
        })
    }

    /// A class property's initializer, and whether it's declared with
    /// `declare`.
    fn property_value(
        &self,
        value: &flow::class::property::Value<L, L>,
    ) -> (Option<Expression<'a>>, bool) {
        match value {
            flow::class::property::Value::Declared => (None, true),
            flow::class::property::Value::Uninitialized => (None, false),
            flow::class::property::Value::Initialized(value) => {
                (Some(self.expression(value)), false)
            }
        }
    }

    /// A function without a body, with the signature of a function type.
    fn function_from_type(
        &self,
        span: Span,
        function: &flow::types::Function<L, L>,
    ) -> ArenaBox<'a, Function<'a>> {
        let (type_parameters, this_param, params, return_type) = self.function_type_parts(function);
        Function::boxed(
            span,
            FunctionType::TSEmptyBodyFunctionExpression,
            None,
            false,
            false,
            false,
            type_parameters,
            this_param,
            params,
            return_type,
            None,
            self,
        )
    }

    fn implements(
        &self,
        implements: Option<&flow::class::Implements<L, L>>,
    ) -> ArenaVec<'a, TSClassImplements<'a>> {
        let interfaces = implements.into_iter().flat_map(|implements| {
            implements.interfaces.iter().map(|interface| {
                TSClassImplements::new(
                    self.span(&interface.loc),
                    self.generic_type_name(&interface.id),
                    interface
                        .targs
                        .as_ref()
                        .map(|args| self.type_arguments(args)),
                    self,
                )
            })
        });
        self.vec(interfaces)
    }

    pub(crate) fn decorators(
        &self,
        decorators: &[flow::class::Decorator<L, L>],
    ) -> ArenaVec<'a, Decorator<'a>> {
        self.vec(decorators.iter().map(|decorator| {
            Decorator::new(
                self.span(&decorator.loc),
                self.expression(&decorator.expression),
                self,
            )
        }))
    }

    fn type_alias(
        &self,
        span: Span,
        alias: &st::TypeAlias<L, L>,
        declare: bool,
    ) -> Declaration<'a> {
        Declaration::new_ts_type_alias_declaration(
            span,
            self.binding(&alias.id),
            alias
                .tparams
                .as_ref()
                .map(|params| self.type_parameters(params)),
            self.ts_type(&alias.right),
            declare,
            self,
        )
    }

    /// An opaque type, as an alias of the type it's defined as, or of its
    /// bound where only that is declared.
    fn opaque_type(
        &self,
        span: Span,
        opaque: &st::OpaqueType<L, L>,
        declare: bool,
    ) -> Declaration<'a> {
        let id = self.binding(&opaque.id);
        let r#type = opaque
            .impl_type
            .as_ref()
            .or(opaque.upper_bound.as_ref())
            .or(opaque.legacy_upper_bound.as_ref())
            .map_or_else(
                || TSType::new_ts_unknown_keyword(Span::empty(id.span.end), self),
                |r#type| self.ts_type(r#type),
            );
        Declaration::new_ts_type_alias_declaration(
            span,
            id,
            opaque
                .tparams
                .as_ref()
                .map(|params| self.type_parameters(params)),
            r#type,
            declare,
            self,
        )
    }

    fn interface(
        &self,
        span: Span,
        interface: &st::Interface<L, L>,
        declare: bool,
    ) -> Declaration<'a> {
        let extends = interface.extends.iter().map(|(loc, generic)| {
            TSInterfaceHeritage::new(
                self.span(loc),
                self.generic_type_name(&generic.id),
                generic.targs.as_ref().map(|args| self.type_arguments(args)),
                self,
            )
        });
        let (body_loc, body) = &interface.body;
        Declaration::new_ts_interface_declaration(
            span,
            self.binding(&interface.id),
            interface
                .tparams
                .as_ref()
                .map(|params| self.type_parameters(params)),
            self.vec(extends),
            TSInterfaceBody::boxed(self.span(body_loc), self.signatures(body), self),
            declare,
            self,
        )
    }

    /// A Flow enum, as a TypeScript enum. Members without initializers have
    /// their names as values, as in Flow's string enums.
    fn enum_declaration(
        &self,
        span: Span,
        declaration: &st::EnumDeclaration<L, L>,
        declare: bool,
    ) -> Declaration<'a> {
        use st::enum_declaration::{ExplicitType, Member as M, MemberName};
        let body = &declaration.body;
        let defaults_to_name = matches!(body.explicit_type, None | Some((_, ExplicitType::String)));
        let members = body.members.iter().map(|member| {
            let (loc, id) = match member {
                M::StringMember(member) => (&member.loc, &member.id),
                M::NumberMember(member) => (&member.loc, &member.id),
                M::BooleanMember(member) => (&member.loc, &member.id),
                M::BigIntMember(member) => (&member.loc, &member.id),
                M::DefaultedMember(member) => (&member.loc, &member.id),
            };
            let (name_span, name) = match id {
                MemberName::Identifier(id) => (self.span(&id.loc), id.name.as_str()),
                MemberName::StringLiteral(loc, literal) => (self.span(loc), literal.value.as_str()),
            };
            // Grats reads only string values, and reports any other member
            // at its span.
            let initializer =
                match member {
                    M::StringMember(member) => {
                        let (loc, literal) = &member.init;
                        Some(Expression::new_string_literal(
                            self.span(loc),
                            self.str(&literal.value),
                            None,
                            self,
                        ))
                    }
                    M::DefaultedMember(_) if defaults_to_name => Some(
                        Expression::new_string_literal(name_span, self.str(name), None, self),
                    ),
                    _ => None,
                };
            let id = match id {
                MemberName::Identifier(id) => {
                    TSEnumMemberName::new_identifier(name_span, self.ident(&id.name), self)
                }
                MemberName::StringLiteral(_, literal) => {
                    TSEnumMemberName::new_string(name_span, self.str(&literal.value), None, self)
                }
            };
            TSEnumMember::new(self.span(loc), id, initializer, self)
        });
        Declaration::new_ts_enum_declaration(
            span,
            self.binding(&declaration.id),
            TSEnumBody::new(self.span(&body.loc), self.vec(members), self),
            declaration.const_,
            declare,
            self,
        )
    }

    fn import_declaration(
        &self,
        span: Span,
        import: &st::ImportDeclaration<L, L>,
    ) -> Statement<'a> {
        use st::import_declaration::Specifier;
        let mut specifiers = Vec::new();
        if let Some(default) = &import.default {
            specifiers.push(ImportDeclarationSpecifier::new_import_default_specifier(
                self.span(&default.identifier.loc),
                self.binding(&default.identifier),
                self,
            ));
        }
        match &import.specifiers {
            Some(Specifier::ImportNamedSpecifiers(named)) => {
                for specifier in named {
                    let local = specifier.local.as_ref().unwrap_or(&specifier.remote);
                    let start = specifier
                        .kind_loc
                        .as_ref()
                        .map_or_else(|| self.span(&specifier.remote.loc), |loc| self.span(loc))
                        .start;
                    specifiers.push(ImportDeclarationSpecifier::new_import_specifier(
                        Span::new(start, self.span(&local.loc).end),
                        ModuleExportName::new_identifier_name(
                            self.span(&specifier.remote.loc),
                            self.ident(&specifier.remote.name),
                            self,
                        ),
                        self.binding(local),
                        specifier
                            .kind
                            .as_ref()
                            .map_or(ImportOrExportKind::Value, import_kind),
                        self,
                    ));
                }
            }
            Some(Specifier::ImportNamespaceSpecifier((loc, id))) => {
                specifiers.push(ImportDeclarationSpecifier::new_import_namespace_specifier(
                    self.span(loc),
                    self.binding(id),
                    self,
                ));
            }
            None => {}
        }
        let has_specifiers = import.default.is_some() || import.specifiers.is_some();
        let (source_loc, source) = &import.source;
        Statement::new_import_declaration(
            span,
            has_specifiers.then(|| self.vec(specifiers)),
            self.string_literal(source_loc, source),
            None,
            None,
            import_kind(&import.import_kind),
            self,
        )
    }

    fn export_declaration(
        &self,
        span: Span,
        declaration: Option<Declaration<'a>>,
    ) -> Statement<'a> {
        match declaration {
            Some(declaration) => Statement::new_export_declaration(span, declaration, self),
            None => self.placeholder_statement(span),
        }
    }

    /// `export { .. }`, `export { .. } from`, or `export * from`.
    fn export_specifiers(
        &self,
        span: Span,
        specifiers: Option<&st::export_named_declaration::Specifier<L, L>>,
        source: Option<&(L, flow::StringLiteral<L>)>,
        export_kind: ImportOrExportKind,
    ) -> Statement<'a> {
        use st::export_named_declaration::Specifier;
        let source = source.map(|(loc, literal)| self.string_literal(loc, literal));
        match specifiers {
            Some(Specifier::ExportSpecifiers(specifiers)) => {
                let specifiers = self.vec(specifiers.iter().map(|specifier| {
                    let local_span = self.span(&specifier.local.loc);
                    let local_name = self.ident(&specifier.local.name);
                    // The local names of `export { .. }` refer to bindings in
                    // the file, unlike those of `export { .. } from`.
                    let local = if source.is_some() {
                        ModuleExportName::new_identifier_name(local_span, local_name, self)
                    } else {
                        ModuleExportName::new_identifier_reference(local_span, local_name, self)
                    };
                    let exported = specifier.exported.as_ref().unwrap_or(&specifier.local);
                    ExportSpecifier::new(
                        self.span(&specifier.loc),
                        local,
                        ModuleExportName::new_identifier_name(
                            self.span(&exported.loc),
                            self.ident(&exported.name),
                            self,
                        ),
                        self::export_kind(&specifier.export_kind),
                        self,
                    )
                }));
                match source {
                    Some(source) => Statement::new_export_from_declaration(
                        span,
                        specifiers,
                        source,
                        export_kind,
                        None,
                        self,
                    ),
                    None => {
                        Statement::new_export_named_declaration(span, specifiers, export_kind, self)
                    }
                }
            }
            Some(Specifier::ExportBatchSpecifier(batch)) => match source {
                Some(source) => Statement::new_export_all_declaration(
                    span,
                    batch.specifier.as_ref().map(|id| {
                        ModuleExportName::new_identifier_name(
                            self.span(&id.loc),
                            self.ident(&id.name),
                            self,
                        )
                    }),
                    source,
                    None,
                    export_kind,
                    self,
                ),
                None => self.placeholder_statement(span),
            },
            None => Statement::new_export_named_declaration(span, self.vec([]), export_kind, self),
        }
    }

    fn export_default_declaration(
        &self,
        span: Span,
        declaration: &st::export_default_declaration::Declaration<L, L>,
    ) -> Statement<'a> {
        use st::export_default_declaration::Declaration as D;
        let declaration = match declaration {
            D::Declaration(statement) => match &*statement.0 {
                S::FunctionDeclaration { loc, inner } => {
                    ExportDefaultDeclarationKind::FunctionDeclaration(self.function(
                        self.span(loc),
                        FunctionType::FunctionDeclaration,
                        inner,
                    ))
                }
                S::ClassDeclaration { loc, inner } => {
                    ExportDefaultDeclarationKind::ClassDeclaration(self.class(
                        self.span(loc),
                        ClassType::ClassDeclaration,
                        inner,
                    ))
                }
                _ => return self.placeholder_statement(span),
            },
            D::Expression(expression) => {
                ExportDefaultDeclarationKind::from(self.expression(expression))
            }
        };
        Statement::new_export_default_declaration(span, declaration, self)
    }

    pub(crate) fn string_literal(
        &self,
        loc: &L,
        literal: &flow::StringLiteral<L>,
    ) -> StringLiteral<'a> {
        StringLiteral::new(self.span(loc), self.str(&literal.value), None, self)
    }

    pub(crate) fn binding(&self, id: &flow::Identifier<L, L>) -> BindingIdentifier<'a> {
        BindingIdentifier::new(self.span(&id.loc), self.ident(&id.name), self)
    }
}

fn import_kind(kind: &st::ImportKind) -> ImportOrExportKind {
    match kind {
        st::ImportKind::ImportValue => ImportOrExportKind::Value,
        // A `typeof` import is a type to TypeScript.
        st::ImportKind::ImportType | st::ImportKind::ImportTypeof => ImportOrExportKind::Type,
    }
}

fn export_kind(kind: &st::ExportKind) -> ImportOrExportKind {
    match kind {
        st::ExportKind::ExportValue => ImportOrExportKind::Value,
        st::ExportKind::ExportType => ImportOrExportKind::Type,
    }
}

fn method_kind(kind: &flow::class::MethodKind) -> MethodDefinitionKind {
    match kind {
        flow::class::MethodKind::Constructor => MethodDefinitionKind::Constructor,
        flow::class::MethodKind::Method => MethodDefinitionKind::Method,
        flow::class::MethodKind::Get => MethodDefinitionKind::Get,
        flow::class::MethodKind::Set => MethodDefinitionKind::Set,
    }
}

fn accessibility(
    accessibility: Option<&flow::class::ts_accessibility::TSAccessibility<L>>,
) -> Option<TSAccessibility> {
    use flow::class::ts_accessibility::Kind;
    accessibility.map(|accessibility| match accessibility.kind {
        Kind::Public => TSAccessibility::Public,
        Kind::Protected => TSAccessibility::Protected,
        Kind::Private => TSAccessibility::Private,
    })
}

/// Whether a variance is `+` or `readonly`, which TypeScript writes
/// `readonly`.
pub(crate) fn is_readonly(variance: Option<&flow::Variance<L>>) -> bool {
    matches!(
        variance.map(|variance| &variance.kind),
        Some(flow::VarianceKind::Plus | flow::VarianceKind::Readonly)
    )
}
