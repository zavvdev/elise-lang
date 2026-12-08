use elise::LangErr;

use crate::modules::out::{
    msg_bindings_validator, msg_csv_data_parser, msg_data_binder, msg_parser, msg_semanalyzer,
};

pub fn handle_lang_err(lang_err: LangErr, source_code: Option<&[u8]>, filename: Option<&str>) -> ! {
    use LangErr::{BindingsValidator, CsvDataParser, DataBinder, Parser, Semanalyzer};

    match lang_err {
        Parser(err) => msg_parser::print_err(&err, source_code, filename),
        Semanalyzer(err) => msg_semanalyzer::print_err(&err, source_code, filename),
        CsvDataParser(err) => msg_csv_data_parser::print_err(&err),
        BindingsValidator(err) => msg_bindings_validator::print_err(&err),
        DataBinder(err) => msg_data_binder::print_err(&err),
    }

    std::process::exit(1);
}
