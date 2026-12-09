use crate::codes::{DiagnosticCode, DiagnosticCodeType};
use elise_shared_types::Span;

#[derive(Debug, PartialEq)]
pub enum ArityMismatchKind {
    Eq(usize),
    MoreEq(usize),
    LessEq(usize),
    More(usize),
    Less(usize),
    Range((usize, usize)),
}
impl ArityMismatchKind {
    #[must_use]
    pub fn as_string(&self) -> String {
        match self {
            ArityMismatchKind::Eq(n) => format!("{n}"),
            ArityMismatchKind::MoreEq(n) => format!(">={n}"),
            ArityMismatchKind::LessEq(n) => format!("<={n}"),
            ArityMismatchKind::More(n) => format!(">{n}"),
            ArityMismatchKind::Less(n) => format!("<{n}"),
            ArityMismatchKind::Range((min, max)) => format!(">={min}, <={max}"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum SemanalyzerErr {
    // =================================
    // UNKNOWN START
    // =================================
    UnknFnCall {
        span: Span,
        name: String,
    },
    UnknSlot {
        span: Span,
        name: String,
    },
    UnknType {
        span: Span,
        name: String,
    },
    // =================================
    // UNKNOWN END
    // =================================

    // =================================
    // UNEXPECTED START
    // =================================
    UnexpNode {
        span: Span,
        expected: &'static [&'static str],
        found: &'static str,
    },
    UnexpExpr {
        span: Span,
        found: &'static str,
        expected: &'static [&'static str],
    },
    UnexpType {
        span: Span,
        expected: &'static [&'static str],
        found: &'static str,
    },
    // =================================
    // UNEXPECTED END
    // =================================

    // =================================
    // MISSING START
    // =================================
    MissingGeneric {
        span: Span,
        type_annot: String,
    },

    MissingTypeDefinition {
        span: Span,
        for_name: String,
    },
    // =================================
    // MISSING END
    // =================================
    ArityMismatch {
        fn_name: &'static str,
        kind: ArityMismatchKind,
        found: usize,
        span: Span,
    },

    InvalGeneric {
        span: Span,
        type_annot: String,
    },
    InvalListIndex {
        span: Span,
        found: String,
    },

    UnresolvableTypePath {
        path: String,
        span: Span,
    },

    UnableToCoalesceType {
        name: String,
        span: Span,
    },

    TypedefContextViolation {
        span: Span,
    },

    InconsistentListItems {
        span: Span,
    },

    CannotInferType {
        span: Span,
        name: &'static str,
    },

    UndefinedDataAccess {
        span: Span,
        path: String,
    },

    NumberOverflow {
        span: Span,
    },
}

impl SemanalyzerErr {
    #[must_use]
    pub fn code(&self) -> DiagnosticCodeType {
        match self {
            Self::UnknFnCall { .. } => DiagnosticCode::H201.code(),
            Self::UnknSlot { .. } => DiagnosticCode::H202.code(),
            Self::UnknType { .. } => DiagnosticCode::H203.code(),
            Self::UnexpNode { .. } => DiagnosticCode::H204.code(),
            Self::UnexpExpr { .. } => DiagnosticCode::H205.code(),
            Self::UnexpType { .. } => DiagnosticCode::H206.code(),
            Self::MissingGeneric { .. } => DiagnosticCode::H207.code(),
            Self::MissingTypeDefinition { .. } => DiagnosticCode::H208.code(),
            Self::ArityMismatch { .. } => DiagnosticCode::H209.code(),
            Self::InvalGeneric { .. } => DiagnosticCode::H210.code(),
            Self::UnresolvableTypePath { .. } => DiagnosticCode::H211.code(),
            Self::UnableToCoalesceType { .. } => DiagnosticCode::H212.code(),
            Self::TypedefContextViolation { .. } => DiagnosticCode::H213.code(),
            Self::InconsistentListItems { .. } => DiagnosticCode::H214.code(),
            Self::CannotInferType { .. } => DiagnosticCode::H215.code(),
            Self::UndefinedDataAccess { .. } => DiagnosticCode::H216.code(),
            Self::InvalListIndex { .. } => DiagnosticCode::H217.code(),
            Self::NumberOverflow { .. } => DiagnosticCode::H218.code(),
        }
    }
}
