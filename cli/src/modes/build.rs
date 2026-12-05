use crate::modules::{conf::ModeBuildConf, fsys, out};

pub fn cli_build(conf: &ModeBuildConf) {
    let source_code = match fsys::read_file_bytes(&conf.source_code_path) {
        Ok(desc) => desc.contents,
        Err(e) => {
            handle_fs_err(FSysErr::R {
                msg: e.message,
                path: e.path,
            });
        }
    };

    let schema_source_code = match fsys::read_file_bytes(&conf.data_schema_path) {
        Ok(desc) => desc.contents,
        Err(e) => {
            handle_fs_err(FSysErr::R {
                msg: e.message,
                path: e.path,
            });
        }
    };

    let build_res = elise::build(&source_code, &schema_source_code).unwrap_or_else(|e| {
        handle_lang_err(LangErrHandlerContext {
            lang_err: &e,
            source_code: &source_code,
            schema_source_code: &schema_source_code,
            source_filename: &conf.source_code_path,
            schema_filename: &conf.data_schema_path,
        })
    });

    let out_path = conf.executable_output_path;

    match fsys::write_file(&out_path, &build_res.bytecode) {
        Ok(_) => out::msg_modes::print_build_result(&out_path, build_res.ms),
        Err(err) => handle_fs_err(FSysErr::W {
            msg: err.message,
            path: err.path,
        }),
    }
}
