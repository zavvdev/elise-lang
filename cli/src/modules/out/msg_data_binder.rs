use elise::DataBinderErr;

use crate::out::{
    config::ErrCategory,
    utils::{self},
};

pub fn print_err(err: &DataBinderErr) {
    use DataBinderErr::UnresolvablePath;

    let (category, message) = match err {
        UnresolvablePath { path } => (
            ErrCategory::REFERENCE,
            &format!("Unresolvable path: {path}"),
        ),
    };

    utils::print_err(category, Some(err.code()), message);
}
