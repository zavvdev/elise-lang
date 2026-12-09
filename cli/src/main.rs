//! ELISE CLI
//!
//! This crate is an abstraction around `elise` crate that allows it
//! to run in CLI environment.

pub mod error_handling;
pub mod modes;
pub mod modules;

use std::env;

use error_handling::conf_err;
use modes::{build, exec, run, validate};
use modules::{conf::Conf, out};

fn main() {
    // Override default panic message.
    #[cfg(not(debug_assertions))]
    std::panic::set_hook(Box::new(|info| {
        out::utils::panic_hook(info);
    }));

    // Skip first argument which is the name of the program.
    let args: Vec<String> = env::args().skip(1).collect();

    match Conf::new(&args) {
        Err(conf_err) => conf_err::handle_conf_err(&conf_err),
        Ok(Conf::Run(run_conf)) => run::cli_run(&run_conf),
        Ok(Conf::Build(build_conf)) => build::cli_build(&build_conf),
        Ok(Conf::Exec(exec_conf)) => exec::cli_exec(&exec_conf),
        Ok(Conf::Validate(validate_conf)) => validate::cli_validate(&validate_conf),
    }
}
