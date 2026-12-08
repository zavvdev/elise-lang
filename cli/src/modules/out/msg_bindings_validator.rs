use elise::BindingsValidatorErr;

use crate::out::{config::ErrCategory, utils};

pub fn print_err(err: &BindingsValidatorErr) {
    use BindingsValidatorErr::{MissingTypeDeclaration, TypeMismatch};

    let (category, message) = match err {
        TypeMismatch {
            data_path_info,
            expected,
            found,
        } => (
            ErrCategory::TYPE,
            &format!("Expected to have {expected} type, got {found} on {data_path_info}"),
        ),

        MissingTypeDeclaration {
            data_path_info,
            data_type_info,
        } => (
            ErrCategory::VALIDATION,
            &format!(
                "Missing type declaration for data defined on {data_path_info} that has type {data_type_info}",
            ),
        ),
    };

    utils::print_err(category, Some(err.code()), message);
}
