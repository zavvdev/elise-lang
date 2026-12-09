use crate::codes::{DiagnosticCode, DiagnosticCodeType};

#[derive(Debug, PartialEq)]
pub enum BindingsValidatorErr {
    TypeMismatch {
        data_path_info: String,
        expected: &'static str,
        found: &'static str,
    },

    MissingTypeDeclaration {
        data_path_info: String,
        data_type_info: &'static str,
    },
}

impl BindingsValidatorErr {
    #[must_use]
    pub fn code(&self) -> DiagnosticCodeType {
        match self {
            Self::TypeMismatch { .. } => DiagnosticCode::BV401.code(),
            Self::MissingTypeDeclaration { .. } => DiagnosticCode::BV402.code(),
        }
    }
}
