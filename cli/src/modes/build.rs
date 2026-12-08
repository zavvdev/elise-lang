use elise::{Code, modes::build::BuildErr};

use crate::{
    error_handling::{fsys_err::handle_fs_err, lang_err::handle_lang_err},
    modules::{conf::ModeBuildConf, fsys, out},
};

fn handle_err(conf: &ModeBuildConf, err: BuildErr) -> ! {
    match err.code {
        Code::Source(code) => {
            handle_lang_err(err.lang_err, Some(code), Some(&conf.source_code_path));
        }
        Code::Schema(code) => {
            handle_lang_err(err.lang_err, Some(code), Some(&conf.data_schema_path));
        }
    }
}

pub fn cli_build(conf: &ModeBuildConf) {
    let source_code = match fsys::read_file_bytes(&conf.source_code_path) {
        Ok(desc) => desc.contents,
        Err(e) => handle_fs_err(&e),
    };

    let schema_source_code = match fsys::read_file_bytes(&conf.data_schema_path) {
        Ok(desc) => desc.contents,
        Err(e) => handle_fs_err(&e),
    };

    let build_res =
        elise::build(&source_code, &schema_source_code).unwrap_or_else(|e| handle_err(conf, e));

    match fsys::write_file(&conf.executable_output_path, &build_res.bytecode) {
        Ok(()) => out::msg_modes::print_build_result(&conf.executable_output_path, build_res.ms),
        Err(err) => handle_fs_err(&err),
    }
}
