use std::collections::HashMap;

use elise_frontend_semanalyzer::AnalysisTarget;
use elise_ir_aast::aast_type_annot::{
    AAstNodeTypeAnnot, AAstNodeTypeAnnotCustom, AAstNodeTypeAnnotList, AAstNodeTypeAnnotPrim,
    AAstNodeTypeAnnotRecord,
};
use elise_ir_aast::{AAstNode, AAstNodeCall, AAstNodeCallTypedef};
use elise_ir_bindings::type_bindings::TypeBindingDataType;
use elise_ir_bindings::{
    binding_path::{BindingPath, BindingPathSegment},
    type_bindings::{AliasedTypeBindings, TypeBinding, TypeBindingDesc},
};
use elise_shared_diagnostics::errors_semanalyzer::SemanalyzerErr;
use elise_shared_types::{Name, Span};
use elise_test_utils::test_utils::semanalyze;

mod common;

// ==================================================================
//
// COMMON START
//
// ==================================================================

const ANALYSIS_TARGET: AnalysisTarget = AnalysisTarget::Schema;

#[test]
fn should_fail_for_non_type_annot_nodes() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze("@data", &mut type_bindings_map, ANALYSIS_TARGET);
    assert!(matches!(
        result,
        Err(SemanalyzerErr::TypedefContextViolation { .. })
    ));
}

#[test]
fn should_fail_for_invalid_number_of_arguments() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Age :Int :Int)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::ArityMismatch { .. })));
}

#[test]
fn should_fail_if_first_arg_is_not_ident() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(:Int :Int)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert_eq!(
        result,
        Err(SemanalyzerErr::UnexpNode {
            span: Span { start: 9, end: 13 },
            found: Name::NODE__TYPE_ANNOT,
            expected: &[Name::EXPR__IDENTIFIER]
        })
    );
}

#[test]
fn should_fail_if_second_arg_is_not_type_annot() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(".typedef(Age Age)", &mut type_bindings_map, ANALYSIS_TARGET);
    assert_eq!(
        result,
        Err(SemanalyzerErr::UnexpNode {
            span: Span { start: 13, end: 16 },
            found: Name::NODE__EXPR,
            expected: &[Name::NODE__TYPE_ANNOT]
        })
    );
}

// ==================================================================
//
// COMMON END
//
// ==================================================================

// ==================================================================
//
// INT START
//
// ==================================================================

#[test]
fn should_analyze_int_aliasing() {
    let mut type_bindings_map = HashMap::new();
    let aast = semanalyze(
        ".typedef(Age :Int)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    )
    .unwrap();

    let mut expected_type_binding = TypeBinding::new();
    let mut expected_type_bindings_map: AliasedTypeBindings = HashMap::new();
    let mut expected_aast: Vec<AAstNode> = vec![];

    expected_type_binding.map.insert(
        BindingPath::new(),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Int,
            span: Span { start: 13, end: 17 },
        },
    );
    expected_type_bindings_map.insert("Age".to_string(), expected_type_binding);

    expected_aast.push(AAstNode::Call(AAstNodeCall::Typedef(AAstNodeCallTypedef {
        span: Span { start: 0, end: 18 },
        alias: "Age".to_string(),
        annot: AAstNodeTypeAnnot::Int(AAstNodeTypeAnnotPrim {
            span: Span { start: 13, end: 17 },
        }),
    })));

    assert_eq!(type_bindings_map, expected_type_bindings_map);
    assert_eq!(aast, expected_aast);
}

#[test]
fn should_fail_if_int_has_generic() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Age :Int<:Int>)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert_eq!(
        result,
        Err(SemanalyzerErr::UnexpNode {
            found: Name::NODE__GENERIC,
            expected: &[],
            span: Span { start: 17, end: 22 }
        })
    );
}

// ==================================================================
//
// INT END
//
// ==================================================================

// ==================================================================
//
// STR START
//
// ==================================================================

#[test]
fn should_analyze_str_aliasing() {
    let mut type_bindings_map = HashMap::new();
    let aast = semanalyze(
        ".typedef(Test :Str)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    )
    .unwrap();

    let mut expected_type_binding = TypeBinding::new();
    let mut expected_type_bindings_map: AliasedTypeBindings = HashMap::new();
    let mut expected_aast: Vec<AAstNode> = vec![];

    expected_type_binding.map.insert(
        BindingPath::new(),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Str,
            span: Span { start: 14, end: 18 },
        },
    );
    expected_type_bindings_map.insert("Test".to_string(), expected_type_binding);

    expected_aast.push(AAstNode::Call(AAstNodeCall::Typedef(AAstNodeCallTypedef {
        span: Span { start: 0, end: 19 },
        alias: "Test".to_string(),
        annot: AAstNodeTypeAnnot::Str(AAstNodeTypeAnnotPrim {
            span: Span { start: 14, end: 18 },
        }),
    })));

    assert_eq!(type_bindings_map, expected_type_bindings_map);
    assert_eq!(aast, expected_aast);
}

#[test]
fn should_fail_if_str_has_generic() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Test :Str<:Int>)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert_eq!(
        result,
        Err(SemanalyzerErr::UnexpNode {
            found: Name::NODE__GENERIC,
            expected: &[],
            span: Span { start: 18, end: 23 }
        })
    );
}

// ==================================================================
//
// INT END
//
// ==================================================================

// ==================================================================
//
// LIST START
//
// ==================================================================

#[test]
fn should_analyze_list_aliasing() {
    let mut type_bindings_map = HashMap::new();
    let aast = semanalyze(
        ".typedef(Data :List<:Int>)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    )
    .unwrap();

    let mut expected_type_binding = TypeBinding::new();
    let mut expected_type_bindings_map: AliasedTypeBindings = HashMap::new();
    let mut expected_aast: Vec<AAstNode> = vec![];

    expected_type_binding.map.insert(
        BindingPath::new(),
        TypeBindingDesc {
            dtype: TypeBindingDataType::List,
            span: Span { start: 14, end: 25 },
        },
    );
    expected_type_binding.map.insert(
        BindingPath::from(vec![BindingPathSegment::AbstractIndex]),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Int,
            span: Span { start: 20, end: 24 },
        },
    );

    expected_type_bindings_map.insert("Data".to_string(), expected_type_binding);

    expected_aast.push(AAstNode::Call(AAstNodeCall::Typedef(AAstNodeCallTypedef {
        span: Span { start: 0, end: 26 },
        alias: "Data".to_string(),
        annot: AAstNodeTypeAnnot::List(AAstNodeTypeAnnotList {
            span: Span { start: 14, end: 25 },
            item_type: Box::new(AAstNodeTypeAnnot::Int(AAstNodeTypeAnnotPrim {
                span: Span { start: 20, end: 24 },
            })),
        }),
    })));

    assert_eq!(type_bindings_map, expected_type_bindings_map);
    assert_eq!(aast, expected_aast);
}

#[test]
fn should_fail_if_list_has_no_generic() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Age :List)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::MissingGeneric { .. })));
}

#[test]
fn should_fail_if_list_has_invalid_generic() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        r#".typedef(Age :List<{ "id" :Int }>)"#,
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::InvalGeneric { .. })));
}

// ==================================================================
//
// LIST END
//
// ==================================================================

// ==================================================================
//
// RECORD START
//
// ==================================================================

#[test]
fn should_analyze_record_aliasing() {
    let mut type_bindings_map = HashMap::new();
    let aast = semanalyze(
        r#".typedef (User :Record<{ "id" :Int }>)"#,
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    )
    .unwrap();

    let mut expected_type_binding = TypeBinding::new();
    let mut expected_type_bindings_map: AliasedTypeBindings = HashMap::new();
    let mut expected_aast: Vec<AAstNode> = vec![];

    expected_type_binding.map.insert(
        BindingPath::new(),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Record,
            span: Span { start: 15, end: 37 },
        },
    );
    expected_type_binding.map.insert(
        BindingPath::from(vec![BindingPathSegment::Field("id".to_string())]),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Int,
            span: Span { start: 30, end: 34 },
        },
    );

    expected_type_bindings_map.insert("User".to_string(), expected_type_binding);

    expected_aast.push(AAstNode::Call(AAstNodeCall::Typedef(AAstNodeCallTypedef {
        span: Span { start: 0, end: 38 },
        alias: "User".to_string(),
        annot: AAstNodeTypeAnnot::Record(AAstNodeTypeAnnotRecord {
            span: Span { start: 15, end: 37 },
            entries: vec![(
                "id".to_string(),
                AAstNodeTypeAnnot::Int(AAstNodeTypeAnnotPrim {
                    span: Span { start: 30, end: 34 },
                }),
            )],
        }),
    })));

    assert_eq!(type_bindings_map, expected_type_bindings_map);
    assert_eq!(aast, expected_aast);
}

#[test]
fn should_fail_if_record_has_no_generic() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(User :Record)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::MissingGeneric { .. })));
}

#[test]
fn should_fail_if_record_has_invalid_generic() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Age :Record<:Int>)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::InvalGeneric { .. })));
}

// ==================================================================
//
// RECORD END
//
// ==================================================================

// ==================================================================
//
// CUSTOM START
//
// ==================================================================

#[test]
fn should_fail_if_custom_alias_has_generic() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Age :Some<:Int>)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert_eq!(
        result,
        Err(SemanalyzerErr::UnexpNode {
            found: Name::NODE__GENERIC,
            expected: &[],
            span: Span { start: 18, end: 23 }
        })
    );
}

#[test]
fn should_fail_if_custom_is_aliasing_undefined() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Age :Some)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::UnknType { .. })));
}

#[test]
fn should_fail_if_custom_aliasing_itself() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        ".typedef(Age :Age)",
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::UnknType { .. })));
}

#[test]
fn should_fail_if_custom_aliasing_itself_deep() {
    let mut type_bindings_map = HashMap::new();
    let result = semanalyze(
        r#".typedef(Age :Record<{ "some" :Age }>)"#,
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    );
    assert!(matches!(result, Err(SemanalyzerErr::UnknType { .. })));
}

#[test]
fn should_analyze_correctly_when_we_have_following_primitive_after_custom() {
    let mut type_bindings_map = HashMap::new();
    let aast = semanalyze(
        r#"
        .typedef (Address :Record<{ "city" :Str }>)
        .typedef (Row :Record<{ "addr" :Address, "id" :Int }>)
        "#,
        &mut type_bindings_map,
        ANALYSIS_TARGET,
    )
    .unwrap();

    let mut address_type_binding = TypeBinding::new();
    let mut row_type_binding = TypeBinding::new();

    let mut expected_type_bindings_map: AliasedTypeBindings = HashMap::new();
    let mut expected_aast: Vec<AAstNode> = vec![];

    // Address

    address_type_binding.map.insert(
        BindingPath::new(),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Record,
            span: Span { start: 27, end: 51 },
        },
    );
    address_type_binding.map.insert(
        BindingPath::from(vec![BindingPathSegment::Field("city".to_string())]),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Str,
            span: Span { start: 44, end: 48 },
        },
    );
    expected_type_bindings_map.insert("Address".to_string(), address_type_binding);

    expected_aast.push(AAstNode::Call(AAstNodeCall::Typedef(AAstNodeCallTypedef {
        span: Span { start: 9, end: 52 },
        alias: "Address".to_string(),
        annot: AAstNodeTypeAnnot::Record(AAstNodeTypeAnnotRecord {
            span: Span { start: 27, end: 51 },
            entries: vec![(
                "city".to_string(),
                AAstNodeTypeAnnot::Str(AAstNodeTypeAnnotPrim {
                    span: Span { start: 44, end: 48 },
                }),
            )],
        }),
    })));

    // Row

    row_type_binding.map.insert(
        BindingPath::new(),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Record,
            span: Span {
                start: 75,
                end: 114,
            },
        },
    );
    row_type_binding.map.insert(
        BindingPath::from(vec![BindingPathSegment::Field("addr".to_string())]),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Record,
            span: Span { start: 27, end: 51 },
        },
    );
    row_type_binding.map.insert(
        BindingPath::from(vec![
            BindingPathSegment::Field("addr".to_string()),
            BindingPathSegment::Field("city".to_string()),
        ]),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Str,
            span: Span { start: 44, end: 48 },
        },
    );
    row_type_binding.map.insert(
        BindingPath::from(vec![BindingPathSegment::Field("id".to_string())]),
        TypeBindingDesc {
            dtype: TypeBindingDataType::Int,
            span: Span {
                start: 107,
                end: 111,
            },
        },
    );
    expected_type_bindings_map.insert("Row".to_string(), row_type_binding);

    expected_aast.push(AAstNode::Call(AAstNodeCall::Typedef(AAstNodeCallTypedef {
        span: Span {
            start: 61,
            end: 115,
        },
        alias: "Row".to_string(),
        annot: AAstNodeTypeAnnot::Record(AAstNodeTypeAnnotRecord {
            span: Span {
                start: 75,
                end: 114,
            },
            entries: vec![
                (
                    "addr".to_string(),
                    AAstNodeTypeAnnot::Custom(AAstNodeTypeAnnotCustom {
                        span: Span {
                            start: 92,
                            end: 100,
                        },
                        alias: "Address".to_string(),
                    }),
                ),
                (
                    "id".to_string(),
                    AAstNodeTypeAnnot::Int(AAstNodeTypeAnnotPrim {
                        span: Span {
                            start: 107,
                            end: 111,
                        },
                    }),
                ),
            ],
        }),
    })));

    assert_eq!(type_bindings_map, expected_type_bindings_map);
    assert_eq!(aast, expected_aast);
}

// ==================================================================
//
// CUSTOM END
//
// ==================================================================
