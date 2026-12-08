use crate::codes::{DiagnosticCode, DiagnosticCodeType};

#[derive(Debug, PartialEq)]
pub enum DataBinderErr {
    UnresolvablePath { path: String },
}

impl DataBinderErr {
    #[must_use]
    pub fn code(&self) -> DiagnosticCodeType {
        match self {
            Self::UnresolvablePath { .. } => DiagnosticCode::DB501.code(),
        }
    }
}
