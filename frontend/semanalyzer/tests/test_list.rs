use std::collections::HashMap;

use elise_frontend_semanalyzer::AnalysisTarget;
use elise_ir_aast::{
    AAstNode,
    aast_node_literal::{AAstNodeLiteral, AAstNodeLiteralList, AAstNodeLiteralPrim},
};
use elise_shared_diagnostics::errors_semanalyzer::SemanalyzerErr;
use elise_shared_types::{Name, Span};
use elise_test_utils::test_utils::semanalyze;

mod common;

// ==================================================================
//
// ERROR CASES START
//
// ==================================================================

#[test]
fn should_fail_if_item_types_differ() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        r#"[1, "2"]"#,
        &mut type_bindings_map,
        AnalysisTarget::Source,
    );
    assert_eq!(
        result,
        Err(SemanalyzerErr::InconsistentListItems {
            span: Span { start: 4, end: 7 }
        })
    );
}

#[test]
fn should_fail_for_unsupported_items() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        r"[.typedef(Some :Int)]",
        &mut type_bindings_map,
        AnalysisTarget::Source,
    );
    assert_eq!(
        result,
        Err(SemanalyzerErr::UnexpExpr {
            span: Span { start: 1, end: 20 },
            found: Name::EXPR__CALL,
            expected: &[Name::EXPR__LITERAL]
        })
    );
}

// ==================================================================
//
// ERROR CASES END
//
// ==================================================================

// ==================================================================
//
// SUCCESS CASES START
//
// ==================================================================

#[test]
fn should_analyze_list() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(r"[42, 43]", &mut type_bindings_map, AnalysisTarget::Source);
    assert_eq!(
        result,
        Ok(vec![AAstNode::Literal(AAstNodeLiteral::List(
            AAstNodeLiteralList {
                span: Span { start: 0, end: 8 },
                items: vec![
                    AAstNodeLiteral::Int(AAstNodeLiteralPrim {
                        lexeme: "42".to_string(),
                        span: Span { start: 1, end: 3 },
                    }),
                    AAstNodeLiteral::Int(AAstNodeLiteralPrim {
                        lexeme: "43".to_string(),
                        span: Span { start: 5, end: 7 },
                    })
                ]
            }
        ))])
    );
}

#[test]
fn should_analyze_nested_list() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(r"[[1, 2]]", &mut type_bindings_map, AnalysisTarget::Source);

    let expected_result = Ok(vec![AAstNode::Literal(AAstNodeLiteral::List(
        AAstNodeLiteralList {
            span: Span { start: 0, end: 8 },
            items: vec![AAstNodeLiteral::List(AAstNodeLiteralList {
                span: Span { start: 1, end: 7 },
                items: vec![
                    AAstNodeLiteral::Int(AAstNodeLiteralPrim {
                        lexeme: "1".to_string(),
                        span: Span { start: 2, end: 3 },
                    }),
                    AAstNodeLiteral::Int(AAstNodeLiteralPrim {
                        lexeme: "2".to_string(),
                        span: Span { start: 5, end: 6 },
                    }),
                ],
            })],
        },
    ))]);

    assert_eq!(result, expected_result);
}

#[test]
fn should_analyze_nested_list_where_each_has_diff_item_types() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        r#"[[1], ["2"]]"#,
        &mut type_bindings_map,
        AnalysisTarget::Source,
    );

    let expected_result = Ok(vec![AAstNode::Literal(AAstNodeLiteral::List(
        AAstNodeLiteralList {
            span: Span { start: 0, end: 12 },
            items: vec![
                AAstNodeLiteral::List(AAstNodeLiteralList {
                    span: Span { start: 1, end: 4 },
                    items: vec![AAstNodeLiteral::Int(AAstNodeLiteralPrim {
                        lexeme: "1".to_string(),
                        span: Span { start: 2, end: 3 },
                    })],
                }),
                AAstNodeLiteral::List(AAstNodeLiteralList {
                    span: Span { start: 6, end: 11 },
                    items: vec![AAstNodeLiteral::Str(AAstNodeLiteralPrim {
                        lexeme: "2".to_string(),
                        span: Span { start: 7, end: 10 },
                    })],
                }),
            ],
        },
    ))]);

    assert_eq!(result, expected_result);
}

// ==================================================================
//
// SUCCESS CASES END
//
// ==================================================================
