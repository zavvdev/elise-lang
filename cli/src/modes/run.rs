use elise::{Code, Data, modes::run::RunErr};

use crate::{
    error_handling::{fsys_err::handle_fs_err, lang_err::handle_lang_err},
    modules::{
        conf::{ModeRunConf, types::ConfDataType},
        fsys, out,
    },
};

fn handle_err(conf: &ModeRunConf, err: RunErr) -> ! {
    if let Some(code) = err.code {
        match code {
            Code::Source(code) => {
                handle_lang_err(err.lang_err, Some(code), Some(&conf.source_code_path));
            }
            Code::Schema(code) => {
                handle_lang_err(err.lang_err, Some(code), Some(&conf.data_schema_path));
            }
        }
    } else {
        handle_lang_err(err.lang_err, None, None);
    }
}

fn get_data<'a>(data_type: &ConfDataType, contents: &'a Vec<u8>) -> Data<'a> {
    match data_type {
        ConfDataType::Csv => Data::Csv(contents),
    }
}

pub fn cli_run(conf: &ModeRunConf) {
    let source_code = match fsys::read_file_bytes(&conf.source_code_path) {
        Ok(desc) => desc.contents,
        Err(e) => handle_fs_err(&e),
    };

    let schema_source_code = match fsys::read_file_bytes(&conf.data_schema_path) {
        Ok(desc) => desc.contents,
        Err(e) => handle_fs_err(&e),
    };

    match fsys::read_file_bytes(&conf.data_desc.path) {
        Ok(file_desc) => {
            let run_res = elise::run(
                get_data(&conf.data_desc.ty, &file_desc.contents),
                &source_code,
                &schema_source_code,
            )
            .unwrap_or_else(|e| handle_err(conf, e));

            out::msg_modes::print_run_result(&run_res.output, run_res.ms);

            if conf.print_bytecode {
                out::utils::print_bytecode(&run_res.bytecode);
            }

            if let Some(path) = conf.output_path.as_ref() {
                match fsys::write_file(path, &run_res.output) {
                    Ok(_) => out::utils::print_saved_to(path),
                    Err(err) => handle_fs_err(&err),
                }
            }
        }
        Err(err) => handle_fs_err(&err),
    }
}
