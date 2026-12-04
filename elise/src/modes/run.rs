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

pub struct RunResultOk {
    pub ms: u128,
    pub output: String,
    pub bytecode: String,
}

pub struct RunResultErr<'a> {
    lang_err: LangErr,
    code: Code<'a>,
}

pub fn run<'a>(
    data: Data<'a>,
    code_source: &'a [u8],
    code_schema: &'a [u8],
) -> Result<RunResultOk, RunResultErr<'a>> {
    // TODO: this flow is for testing only.
    // Split it into separate threads and make it look normal.

    let start = Instant::now();

    let code_source_ast = Prelude::new(code_source)
        .parse()
        .map_err(|parser_err| RunResultErr {
            lang_err: LangErr::Parser(parser_err),
            code: Code::Source(code_source),
        })?;

    let schema_ast = Prelude::new(schema)
        .parse()
        .map_err(LangErr::ParserSchema)?;

    let mut schema_type_bindings: AliasedTypeBindings = HashMap::new();
    let _schema_aast = Harmony::new(&schema_ast, &mut schema_type_bindings, true)
        .annotate()
        .map_err(LangErr::SemanalyzerSchema)?;

    let _code_aast = Harmony::new(&code_ast, &mut schema_type_bindings, false)
        .annotate()
        .map_err(LangErr::SemanalyzerSource)?;

    // TODO: We must have some other way for determining data type. Maybe data arg must be Data
    // struct with type enum Csv|Json

    match data {
        Data::Csv(csv_data) => {
            let parsed = CsvDataParser::new(csv_data)
                .parse()
                .map_err(LangErr::CsvDataParser)?;

            println!("parsed csv: {:#?}", parsed);

            let csv_source_code = CsvDataAdapter::translate(&parsed);

            println!("csv source code: {:#?}", from_utf8(&csv_source_code));

            let csv_ast = Prelude::new(&csv_source_code)
                .parse()
                .map_err(LangErr::ParserSource)?;

            println!("csv ast: {:#?}", csv_ast);

            let mut csv_type_bindings = HashMap::new();
            let csv_aast = Harmony::new(&csv_ast, &mut csv_type_bindings, false)
                .annotate()
                .map_err(LangErr::SemanalyzerSchema)?;

            if let Some(schema_binding) = schema_type_bindings.get(Name::TYPE_ANNOT__SLOT_DATA) {
                for csv_aast_node in csv_aast {
                    if let AAstNode::Literal(data_node) = csv_aast_node {
                        let data_bindings = DataBinder::new(&data_node)
                            .bind()
                            .map_err(LangErr::DataBinder)?;

                        validate_bindings(&data_bindings, schema_binding)
                            .map_err(LangErr::BindingsValidator)?;
                    }
                }
            }
        }
    }

    Ok(RunResultOk {
        ms: start.elapsed().as_millis(),
        output: String::from("123"),
        bytecode: String::from("CALL a [1] [0]"),
    })
}
