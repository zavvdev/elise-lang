use crate::modules::{conf::ModeRunConf, fsys, out};

pub fn cli_run(conf: &ModeRunConf) {
    let source_code = match fsys::read_file_bytes(&conf.source_code_path) {
        Ok(desc) => desc.contents,
        Err(e) => {
            handle_fs_err(FSysErr::R {
                msg: e.message,
                path: e.path,
            });
        }
    };

    // We need to keep schema source code globally available in order to
    // be able to pass it to the function that handles errors.
    let schema_source_code = match fsys::read_file_bytes(&conf.data_schema_path) {
        Ok(desc) => desc.contents,
        Err(e) => {
            handle_fs_err(FSysErr::R {
                msg: e.message,
                path: e.path,
            });
        }
    };

    match fsys::read_file_bytes(&conf.data_path) {
        Ok(data_desc) => {
            let run_res = elise::run(&data_desc.contents, &source_code, &schema_source_code)
                .unwrap_or_else(|e| {
                    handle_lang_err(LangErrHandlerContext {
                        lang_err: &e,
                        source_code: &source_code,
                        schema_source_code: &schema_source_code,
                        source_filename: &conf.source_code_path,
                        schema_filename: &conf.data_schema_path,
                    })
                });

            out::msg_modes::print_run_result(&run_res.output, run_res.ms);

            if conf.print_bytecode {
                out::utils::print_bytecode(&run_res.bytecode);
            }

            if let Some(path) = conf.output_path.as_ref() {
                match fsys::write_file(path, &run_res.output) {
                    Ok(_) => out::utils::print_saved_to(path),
                    Err(err) => handle_fs_err(FSysErr::W {
                        msg: err.message,
                        path: err.path,
                    }),
                }
            }
        }
        Err(data_read_err) => handle_fs_err(FSysErr::R {
            msg: data_read_err.message,
            path: data_read_err.path,
        }),
    }
}
