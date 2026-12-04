use std::time::Instant;

use elise_shared_diagnostics::LangErr;

pub struct BuildResultOk {
    pub ms: u128,
    pub bytecode: String,
}

pub struct BuildResultErr {
    lang_err: LangErr,
}

pub fn build<'a>(
    _code_source: &'a [u8],
    _code_schema: &'a [u8],
) -> Result<BuildResultOk, BuildResultErr> {
    let start = Instant::now();

    println!("BUILD MODE");

    Ok(BuildResultOk {
        ms: start.elapsed().as_millis(),
        bytecode: String::from("CALL a [1] [0]"),
    })
}
