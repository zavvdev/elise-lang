use std::collections::HashMap;

use elise_frontend_semanalyzer::AnalysisTarget;
use elise_ir_aast::{AAstNode, aast_node_slot::AAstNodeSlot};
use elise_shared_diagnostics::errors_semanalyzer::SemanalyzerErr;
use elise_shared_types::Span;
use elise_test_utils::test_utils::semanalyze;

mod common;

#[test]
fn should_fail_for_unknown_slot() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze("@unknown", &mut type_bindings_map, AnalysisTarget::Source);
    assert!(matches!(result, Err(SemanalyzerErr::UnknSlot { .. })));
}

#[test]
fn should_emit_data_slot_node() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze("@data", &mut type_bindings_map, AnalysisTarget::Source);
    assert_eq!(
        result,
        Ok(vec![AAstNode::SlotData(AAstNodeSlot {
            span: Span { start: 0, end: 5 }
        })])
    );
}
