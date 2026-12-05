use crate::modules::{conf::ModeValidateConf, fsys, out};
use elise;

pub fn cli_validate(conf: &ModeValidateConf) {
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
            let validate_res = elise::validate(&data_desc.contents, &schema_source_code)
                .unwrap_or_else(|e| {
                    handle_lang_err(LangErrHandlerContext {
                        lang_err: &e,
                        source_code: &[],
                        schema_source_code: &schema_source_code,
                        source_filename: "",
                        schema_filename: &conf.data_schema_path,
                    })
                });

            out::msg_modes::print_validate_result(validate_res.ms);
        }
        Err(data_read_err) => handle_fs_err(FSysErr::R {
            msg: data_read_err.message,
            path: data_read_err.path,
        }),
    };
}
