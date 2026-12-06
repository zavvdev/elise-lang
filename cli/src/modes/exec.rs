use elise::Data;

use crate::{
    error_handling::{fsys_err::handle_fs_err, lang_err::handle_lang_err},
    modules::{
        conf::{ModeExecConf, types::ConfDataType},
        fsys, out,
    },
};

fn get_data<'a>(data_type: &ConfDataType, contents: &'a [u8]) -> Data<'a> {
    match data_type {
        ConfDataType::Csv => Data::Csv(contents),
    }
}

pub fn cli_exec(conf: &ModeExecConf) {
    match (
        fsys::read_file_bytes(&conf.executable_path),
        fsys::read_file_bytes(&conf.data_desc.path),
    ) {
        (Ok(executable_desc), Ok(data_desc)) => {
            let exec_res = elise::exec(
                &executable_desc.contents,
                get_data(&conf.data_desc.ty, &data_desc.contents),
            )
            .unwrap_or_else(|e| {
                handle_lang_err(e.lang_err, None, None);
            });

            out::msg_modes::print_run_result(&exec_res.output, exec_res.ms);
        }
        (Err(err), _) => handle_fs_err(&err),
        (_, Err(err)) => handle_fs_err(&err),
    };
}
