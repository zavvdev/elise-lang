use std::collections::HashMap;

use elise_frontend_semanalyzer::AnalysisTarget;
use elise_ir_aast::{
    AAstNode,
    aast_node_literal::{AAstNodeLiteral, AAstNodeLiteralPrim},
};
use elise_shared_types::Span;
use elise_test_utils::test_utils::semanalyze;

mod common;

#[test]
fn should_analyze_int() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze("42", &mut type_bindings_map, AnalysisTarget::Source);
    assert_eq!(
        result,
        Ok(vec![AAstNode::Literal(AAstNodeLiteral::Int(
            AAstNodeLiteralPrim {
                span: Span { start: 0, end: 2 },
                lexeme: "42".to_string()
            }
        ))])
    );
}

#[test]
fn should_analyze_str() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(r#""elise""#, &mut type_bindings_map, AnalysisTarget::Source);
    assert_eq!(
        result,
        Ok(vec![AAstNode::Literal(AAstNodeLiteral::Str(
            AAstNodeLiteralPrim {
                span: Span { start: 0, end: 7 },
                lexeme: "elise".to_string()
            }
        ))])
    );
}
