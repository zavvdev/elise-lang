use crate::{
    modules::fsys::types::FSysErr,
    out::{config::ErrCategory, utils},
};

pub fn print_err(err: &FSysErr) {
    let message = match err {
        FSysErr::R { msg, path } => &format!("Unable to read '{}' ({})", path, msg),
        FSysErr::W { msg, path } => &format!("Unable to write '{}' ({})", path, msg),
    };
    utils::print_err(ErrCategory::FS, None, message);
}
