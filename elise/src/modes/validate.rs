use std::time::Instant;

use elise_shared_diagnostics::LangErr;

pub struct ValidateResultOk {
    pub ms: u128,
}

pub struct ValidateResultErr {
    lang_err: LangErr,
}

pub fn validate<'a>(
    _data: &'a [u8],
    _code_schema: &'a [u8],
) -> Result<ValidateResultOk, ValidateResultErr> {
    let start = Instant::now();

    println!("VALIDATE MODE");

    Ok(ValidateResultOk {
        ms: start.elapsed().as_millis(),
    })
}
