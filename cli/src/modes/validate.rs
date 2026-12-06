use crate::{
    error_handling::{fsys_err::handle_fs_err, lang_err::handle_lang_err},
    modules::{
        conf::{ModeValidateConf, types::ConfDataType},
        fsys, out,
    },
};
use elise::{self, Data};

fn get_data<'a>(data_type: &ConfDataType, contents: &'a [u8]) -> Data<'a> {
    match data_type {
        ConfDataType::Csv => Data::Csv(contents),
    }
}

pub fn cli_validate(conf: &ModeValidateConf) {
    let schema_source_code = match fsys::read_file_bytes(&conf.data_schema_path) {
        Ok(desc) => desc.contents,
        Err(e) => handle_fs_err(&e),
    };

    match fsys::read_file_bytes(&conf.data_desc.path) {
        Ok(data_desc) => {
            let validate_res = elise::validate(
                get_data(&conf.data_desc.ty, &data_desc.contents),
                &schema_source_code,
            )
            .unwrap_or_else(|e| {
                handle_lang_err(e.lang_err, None, None);
            });

            out::msg_modes::print_validate_result(validate_res.ms);
        }
        Err(err) => handle_fs_err(&err),
    };
}
