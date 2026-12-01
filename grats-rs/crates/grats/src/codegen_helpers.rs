use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_span::SPAN;

use crate::codegen::ts_ast_builder::TsAstBuilder;

pub const ASSERT_NON_NULL_HELPER: &str = "assertNonNull";

/// ```ts
/// function assertNonNull<T>(value: T | PromiseLike<T>): T | PromiseLike<T> {
///   if (value == null)
///     throw new Error("Cannot return null for semantically non-nullable field.");
///   if (typeof (value as PromiseLike<T>).then === "function")
///     return (value as PromiseLike<T>).then(assertNonNull);
///   return value;
/// }
/// ```
///
/// Not `async`: a sync resolver must stay sync, because graphql-js completes a
/// Promise on a much slower path.
pub fn create_assert_non_null_helper<'a>(ts: &TsAstBuilder<'a>) -> Statement<'a> {
    let arg_name = "value";
    let t = "T";
    let t_reference = || ts.type_reference(t, vec![]);
    let promise_like_t = || ts.type_reference("PromiseLike", vec![t_reference()]);
    let value_or_promise_like_t = || {
        TSType::new_ts_union_type(
            SPAN,
            ArenaVec::from_array_in([t_reference(), promise_like_t()], ts),
            ts,
        )
    };
    let value_as_promise_like = || {
        Expression::new_parenthesized_expression(
            SPAN,
            Expression::new_ts_as_expression(SPAN, ts.identifier(arg_name), promise_like_t(), ts),
            ts,
        )
    };

    Statement::from(ts.function(
        ASSERT_NON_NULL_HELPER,
        false,
        Some(vec![t]),
        vec![ts.param(arg_name, Some(value_or_promise_like_t()))],
        Some(value_or_promise_like_t()),
        ts.block(vec![
            Statement::new_if_statement(
                SPAN,
                Expression::new_binary_expression(
                    SPAN,
                    ts.identifier(arg_name),
                    BinaryOperator::Equality,
                    Expression::new_null_literal(SPAN, ts),
                    ts,
                ),
                Statement::new_throw_statement(
                    SPAN,
                    ts.new_expression(
                        ts.identifier("Error"),
                        vec![ts.string_literal(
                            "Cannot return null for semantically non-nullable field.",
                        )],
                    ),
                    ts,
                ),
                None,
                ts,
            ),
            Statement::new_if_statement(
                SPAN,
                Expression::new_binary_expression(
                    SPAN,
                    Expression::new_unary_expression(
                        SPAN,
                        UnaryOperator::Typeof,
                        ts.property_access(value_as_promise_like(), "then"),
                        ts,
                    ),
                    BinaryOperator::StrictEquality,
                    ts.string_literal("function"),
                    ts,
                ),
                ts.return_statement(ts.call(
                    ts.property_access(value_as_promise_like(), "then"),
                    vec![ts.identifier(ASSERT_NON_NULL_HELPER)],
                )),
                None,
                ts,
            ),
            ts.return_statement(ts.identifier(arg_name)),
        ]),
    ))
}
