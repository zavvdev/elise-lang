use std::time::Instant;

use elise_shared_diagnostics::LangErr;

use crate::Data;

pub struct ExecOk {
    pub ms: u128,
    pub output: String,
}

pub struct ExecErr {
    pub lang_err: LangErr,
}

pub fn exec<'a>(_bytecode: &'a [u8], _data: Data<'a>) -> Result<ExecOk, ExecErr> {
    let start = Instant::now();

    println!("EXEC MODE");

    Ok(ExecOk {
        ms: start.elapsed().as_millis(),
        output: String::from("Exec Result Output"),
    })
}
