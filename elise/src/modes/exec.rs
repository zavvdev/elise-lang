use std::time::Instant;

use elise_shared_diagnostics::LangErr;

pub struct ExecResultOk {
    pub ms: u128,
    pub output: String,
}

pub struct ExecResultErr {
    lang_err: LangErr,
}

pub fn exec<'a>(_bytecode: &'a [u8], _data: &'a [u8]) -> Result<ExecResultOk, ExecResultErr> {
    let start = Instant::now();

    println!("EXEC MODE");

    Ok(ExecResultOk {
        ms: start.elapsed().as_millis(),
        output: String::from("Exec Result Output"),
    })
}
