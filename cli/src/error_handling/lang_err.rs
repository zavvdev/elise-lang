pub fn handle_lang_err(ctx: LangErrHandlerContext) -> ! {
    use LangErr::*;

    match ctx.lang_err {
        ParserSource(err) => msg_parser::print_err(err, ctx.source_code, ctx.source_filename),
        ParserSchema(err) => {
            msg_parser::print_err(err, ctx.schema_source_code, ctx.schema_filename)
        }
        SemanalyzerSource(err) => {
            msg_semanalyzer::print_err(err, ctx.source_code, ctx.source_filename)
        }
        SemanalyzerSchema(err) => {
            msg_semanalyzer::print_err(err, ctx.schema_source_code, ctx.schema_filename)
        }
        CsvDataParser(err) => msg_csv_data_parser::print_err(err),
        BindingsValidator(err) => msg_bindings_validator::print_err(err),
        DataBinder(err) => msg_data_binder::print_err(err),
    }

    std::process::exit(1);
}
