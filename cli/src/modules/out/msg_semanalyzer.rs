use elise::{SemanalyzerErr, Span};

use crate::out::{
    config::ErrCategory,
    utils::{self, get_source_code_slice, print_err_source_code_pos, print_source_code_slice},
};

pub fn print_err(sema_err: &SemanalyzerErr, source_code: Option<&[u8]>, filename: Option<&str>) {
    use SemanalyzerErr::{
        ArityMismatch, CannotInferType, InconsistentListItems, InvalGeneric, InvalListIndex,
        MissingGeneric, MissingTypeDefinition, NumberOverflow, TypedefContextViolation,
        UnableToCoalesceType, UndefinedDataAccess, UnexpExpr, UnexpNode, UnexpType, UnknFnCall,
        UnknSlot, UnknType, UnresolvableTypePath,
    };

    let (category, message, span): (&str, &str, &Span) = match sema_err {
        ArityMismatch {
            fn_name,
            found,
            span,
            kind,
        } => (
            ErrCategory::SEMANTIC,
            &format!(
                "Invalid number of arguments for \"{}\" function. Expected: {}, found: {}",
                fn_name,
                kind.as_string(),
                found,
            ),
            span,
        ),

        UnknFnCall { span, name } => (
            ErrCategory::REFERENCE,
            &format!(r#"Cannot find function named "{name}""#),
            span,
        ),

        UnknSlot { span, name } => (
            ErrCategory::REFERENCE,
            &format!(r#"Cannot find slot named "{name}""#),
            span,
        ),

        UnknType { span, name } => (
            ErrCategory::REFERENCE,
            &format!(r#"Cannot find type definition named "{name}""#),
            span,
        ),

        UnexpNode {
            span,
            expected,
            found,
        } => match expected.as_slice() {
            [] => (ErrCategory::SEMANTIC, &format!("Unexpected {found}"), span),
            [only] => (
                ErrCategory::SEMANTIC,
                &format!("Unexpected node. Expected {only}, found {found}"),
                span,
            ),
            _ => (
                ErrCategory::SEMANTIC,
                &format!(
                    "Unexpected node. Expected one of [{}], found {}",
                    expected.join(", "),
                    found
                ),
                span,
            ),
        },

        UnexpExpr {
            span,
            found,
            expected,
        } => match expected.as_slice() {
            [] => (ErrCategory::SEMANTIC, &format!("Unexpected {found}"), span),
            [only] => (
                ErrCategory::SEMANTIC,
                &format!("Unexpected expression. Expected {only}, found {found}"),
                span,
            ),
            _ => (
                ErrCategory::SEMANTIC,
                &format!(
                    "Unexpected expression. Expected one of [{}], found {}",
                    expected.join(", "),
                    found
                ),
                span,
            ),
        },

        UnexpType {
            span,
            expected,
            found,
        } => match expected.as_slice() {
            [] => (ErrCategory::TYPE, &format!("Unexpected type {found}"), span),
            [only] => (
                ErrCategory::TYPE,
                &format!("Unexpected type. Expected {only}, found {found}"),
                span,
            ),
            _ => (
                ErrCategory::TYPE,
                &format!(
                    "Unexpected type. Expected one of [{}], found {}",
                    expected.join(", "),
                    found
                ),
                span,
            ),
        },

        MissingGeneric { span, type_annot } => (
            ErrCategory::TYPE,
            &format!("Missing generic for {type_annot} type"),
            span,
        ),

        MissingTypeDefinition { span, for_name } => (
            ErrCategory::TYPE,
            &format!("Missing type definition for {for_name}"),
            span,
        ),

        InvalGeneric { span, type_annot } => (
            ErrCategory::TYPE,
            &format!("Invalid generic for {type_annot}"),
            span,
        ),
        InvalListIndex { span, found } => (
            ErrCategory::SEMANTIC,
            &format!("Invalid list index. Expected unsigned integer, found {found}"),
            span,
        ),

        UnresolvableTypePath { path, span } => (
            ErrCategory::REFERENCE,
            &format!("Unable to resolve type definition following {path}"),
            span,
        ),

        UnableToCoalesceType { name, span } => (
            ErrCategory::TYPE,
            &format!("Unable to coalesce {name} type"),
            span,
        ),

        TypedefContextViolation { span } => (
            ErrCategory::SEMANTIC,
            "Only type definitions are supported in this context",
            span,
        ),

        InconsistentListItems { span } => (
            ErrCategory::TYPE,
            "List can contain only elements of the same type",
            span,
        ),

        CannotInferType { span, name } => (
            ErrCategory::TYPE,
            &format!("Unable to infer type from {name}"),
            span,
        ),

        UndefinedDataAccess { span, path } => (
            ErrCategory::REFERENCE,
            &format!("Nothing exists by following this data access path {path}"),
            span,
        ),

        NumberOverflow { span } => (
            ErrCategory::SEMANTIC,
            "Number is too large to fit in target type",
            span,
        ),
    };

    utils::print_err(category, Some(sema_err.code()), message);

    if let Some(source_code) = source_code
        && let Some(code) = get_source_code_slice(source_code, span.start)
    {
        if let Some(filename) = filename {
            print_err_source_code_pos(code.pos, filename);
        }
        print_source_code_slice(&code.slice, code.pos.col);
    }
}
