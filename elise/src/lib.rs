// Public interface

pub mod modes;
pub mod types;

pub use crate::modes::build::build;
pub use crate::modes::exec::exec;
pub use crate::modes::run::run;
pub use crate::modes::validate::validate;
pub use crate::types::{Code, Data};

pub use elise_shared_diagnostics::LangErr;
pub use elise_shared_diagnostics::codes::DiagnosticCodeType;
pub use elise_shared_diagnostics::errors_bindings_validator::BindingsValidatorErr;
pub use elise_shared_diagnostics::errors_csv_data_parser::CsvDataParserErr;
pub use elise_shared_diagnostics::errors_data_binder::DataBinderErr;
pub use elise_shared_diagnostics::errors_parser::ParserErr;
pub use elise_shared_diagnostics::errors_semanalyzer::SemanalyzerErr;
pub use elise_shared_types::{Span, TablePos};
