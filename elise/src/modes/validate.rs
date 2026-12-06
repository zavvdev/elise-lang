use std::time::Instant;

use elise_shared_diagnostics::LangErr;

use crate::Data;

pub struct ValidateOk {
    pub ms: u128,
}

pub struct ValidateErr {
    pub lang_err: LangErr,
}

pub fn validate<'a>(_data: Data<'a>, _code_schema: &'a [u8]) -> Result<ValidateOk, ValidateErr> {
    let start = Instant::now();

    println!("VALIDATE MODE");

    Ok(ValidateOk {
        ms: start.elapsed().as_millis(),
    })
}
