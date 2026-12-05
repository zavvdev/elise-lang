use crate::modules::{conf::ModeExecConf, fsys, out};

pub fn cli_exec(conf: &ModeExecConf) {
    match (
        fsys::read_file_bytes(&conf.executable_path),
        fsys::read_file_bytes(&conf.data_path),
    ) {
        (Ok(executable_desc), Ok(data_desc)) => {
            let exec_res = elise::exec(&executable_desc.contents, &data_desc.contents)
                .unwrap_or_else(|e| {
                    handle_lang_err(LangErrHandlerContext {
                        lang_err: &e,
                        source_code: &[],
                        schema_source_code: &[],
                        source_filename: "",
                        schema_filename: "",
                    })
                });

            out::msg_modes::print_run_result(&exec_res.output, exec_res.ms);
        }
        (Err(executable_read_err), _) => handle_fs_err(FSysErr::R {
            msg: executable_read_err.message,
            path: executable_read_err.path,
        }),
        (_, Err(data_read_err)) => handle_fs_err(FSysErr::R {
            msg: data_read_err.message,
            path: data_read_err.path,
        }),
    };
}
