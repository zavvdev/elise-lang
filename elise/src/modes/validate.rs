use std::time::Instant;

use elise_shared_diagnostics::LangErr;

pub struct ValidateOk {
    pub ms: u128,
}

pub struct ValidateErr {
    lang_err: LangErr,
}

pub fn validate<'a>(_data: &'a [u8], _code_schema: &'a [u8]) -> Result<ValidateOk, ValidateErr> {
    let start = Instant::now();

    println!("VALIDATE MODE");

    Ok(ValidateOk {
        ms: start.elapsed().as_millis(),
    })
}
