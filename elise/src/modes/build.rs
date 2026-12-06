use std::time::Instant;

use elise_shared_diagnostics::LangErr;

use crate::types::Code;

pub struct BuildOk {
    pub ms: u128,
    pub bytecode: String,
}

pub struct BuildErr<'a> {
    pub lang_err: LangErr,
    pub code: Code<'a>,
}

pub fn build<'a>(_code_source: &'a [u8], _code_schema: &'a [u8]) -> Result<BuildOk, BuildErr<'a>> {
    let start = Instant::now();

    println!("BUILD MODE");

    Ok(BuildOk {
        ms: start.elapsed().as_millis(),
        bytecode: String::from("CALL a [1] [0]"),
    })
}
