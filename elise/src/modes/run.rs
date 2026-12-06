use std::{collections::HashMap, str::from_utf8, time::Instant};

use elise_frontend_binder::{bindings_validator::validate_bindings, data_binder::DataBinder};
use elise_frontend_data::{
    adapter::DataAdapter,
    csv::{csv_data_adapter::CsvDataAdapter, csv_data_parser::CsvDataParser},
};
use elise_frontend_parser::Prelude;
use elise_frontend_semanalyzer::Harmony;
use elise_ir_aast::AAstNode;
use elise_ir_bindings::type_bindings::AliasedTypeBindings;
use elise_shared_diagnostics::LangErr;
use elise_shared_types::Name;

use crate::types::{Code, Data};

pub struct RunOk {
    pub ms: u128,
    pub output: String,
    pub bytecode: String,
}

pub struct RunErr<'a> {
    pub lang_err: LangErr,
    pub code: Option<Code<'a>>,
}

pub fn run<'a>(
    data: Data<'a>,
    code_source: &'a [u8],
    code_schema: &'a [u8],
) -> Result<RunOk, RunErr<'a>> {
    // TODO: this flow is for testing only.
    // Split it into separate threads and make it look normal.

    let start = Instant::now();

    let code_source_ast = Prelude::new(code_source).parse().map_err(|err| RunErr {
        lang_err: LangErr::Parser(err),
        code: Some(Code::Source(code_source)),
    })?;

    let code_schema_ast = Prelude::new(code_schema).parse().map_err(|err| RunErr {
        lang_err: LangErr::Parser(err),
        code: Some(Code::Schema(code_schema)),
    })?;

    let mut schema_type_bindings: AliasedTypeBindings = HashMap::new();
    let _code_schema_aast = Harmony::new(&code_schema_ast, &mut schema_type_bindings, true)
        .annotate()
        .map_err(|err| RunErr {
            lang_err: LangErr::Semanalyzer(err),
            code: Some(Code::Schema(code_schema)),
        })?;

    let _code_source_aast = Harmony::new(&code_source_ast, &mut schema_type_bindings, false)
        .annotate()
        .map_err(|err| RunErr {
            lang_err: LangErr::Semanalyzer(err),
            code: Some(Code::Source(code_source)),
        })?;

    // TODO: We must have some other way for determining data type. Maybe data arg must be Data
    // struct with type enum Csv|Json

    match data {
        Data::Csv(csv_data) => {
            let parsed = CsvDataParser::new(csv_data).parse().map_err(|err| RunErr {
                lang_err: LangErr::CsvDataParser(err),
                code: None,
            })?;

            println!("parsed csv: {:#?}", parsed);

            let csv_source_code = CsvDataAdapter::translate(&parsed);

            println!("csv source code: {:#?}", from_utf8(&csv_source_code));

            let csv_ast = Prelude::new(&csv_source_code)
                .parse()
                .map_err(|err| RunErr {
                    lang_err: LangErr::Parser(err),
                    code: None,
                })?;

            println!("csv ast: {:#?}", csv_ast);

            let mut csv_type_bindings = HashMap::new();
            let csv_aast = Harmony::new(&csv_ast, &mut csv_type_bindings, false)
                .annotate()
                .map_err(|err| RunErr {
                    lang_err: LangErr::Semanalyzer(err),
                    code: None,
                })?;

            if let Some(schema_binding) = schema_type_bindings.get(Name::TYPE_ANNOT__SLOT_DATA) {
                for csv_aast_node in csv_aast {
                    if let AAstNode::Literal(data_node) = csv_aast_node {
                        let data_bindings =
                            DataBinder::new(&data_node)
                                .bind()
                                .map_err(|err| RunErr {
                                    lang_err: LangErr::DataBinder(err),
                                    code: None,
                                })?;

                        validate_bindings(&data_bindings, schema_binding).map_err(
                            |err| RunErr {
                                lang_err: LangErr::BindingsValidator(err),
                                code: None,
                            },
                        )?;
                    }
                }
            }
        }
    }

    Ok(RunOk {
        ms: start.elapsed().as_millis(),
        output: String::from("123"),
        bytecode: String::from("CALL a [1] [0]"),
    })
}
