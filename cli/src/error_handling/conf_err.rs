use crate::modules::{conf::types::ConfErr, out::msg_conf};

pub fn handle_conf_err(err: &ConfErr) -> ! {
    msg_conf::print_err(err);
    std::process::exit(1);
}
