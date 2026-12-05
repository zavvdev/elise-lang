// Public interface

pub mod modes;
pub mod types;

pub use crate::modes::validate::validate;
pub use crate::modes::exec::exec;
pub use crate::modes::build::build;
pub use crate::modes::run::run;
pub use elise_shared_diagnostics::LangErr;
