use std::collections::HashMap;

use elise_frontend_semanalyzer::AnalysisTarget;
use elise_shared_diagnostics::errors_semanalyzer::SemanalyzerErr;
use elise_test_utils::test_utils::semanalyze;

mod common;

#[test]
fn should_fail_for_unknown_fn_call() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(".unknown()", &mut type_bindings_map, AnalysisTarget::Source);
    assert!(matches!(result, Err(SemanalyzerErr::UnknFnCall { .. })));
}
