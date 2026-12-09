pub mod test_utils {
    use std::collections::HashMap;

    use elise_frontend_parser::Prelude;
    use elise_frontend_semanalyzer::Harmony;
    use elise_ir_aast::AAstNode;
    use elise_ir_ast::AstNode;
    use elise_ir_bindings::{
        binding_path::{BindingPath, BindingPathSegment},
        type_bindings::{AliasedTypeBindings, TypeBinding, TypeBindingDataType, TypeBindingDesc},
    };
    use elise_shared_diagnostics::errors_semanalyzer::SemanalyzerErr;
    use elise_shared_types::Span;
    use indexmap::IndexMap;

    // ==================================================================
    //
    // PARSER UTILS START
    //
    // ==================================================================

    /// # Panics
    ///
    /// Will panic if `Prelude.parse` returns `Err` case.
    #[must_use]
    pub fn parse(source_code: &str) -> Vec<AstNode> {
        match Prelude::new(source_code.as_bytes()).parse() {
            Ok(ast) => ast,
            Err(err) => panic!("Prelude returned an error: {err:#?}"),
        }
    }

    // ==================================================================
    //
    // PARSER UTILS END
    //
    // ==================================================================

    // ==================================================================
    //
    // SEMANALYZER START
    //
    // ==================================================================

    /// # Panics
    ///
    /// Will panic if `Prelude.parse` returns `Err` case.
    pub fn semanalyze(
        source_code: &str,
        global_type_bindings: &mut AliasedTypeBindings,
        typedef_mode: bool,
    ) -> Result<Vec<AAstNode>, SemanalyzerErr> {
        match Prelude::new(source_code.as_bytes()).parse() {
            Ok(ast) => Harmony::new(&ast, global_type_bindings, typedef_mode).annotate(),
            Err(err) => panic!("Prelude returned an error: {err:#?}"),
        }
    }

    // ==================================================================
    //
    // SEMANALYZER END
    //
    // ==================================================================

    // ==================================================================
    //
    // TYPE BINDER START
    //
    // ==================================================================

    /// Creates a test bindings map with three values:
    /// `SingleType`, `RecordType` and `ListType`. We can reference
    /// these aliases in tests and pass the result into
    /// Harmony or `TypeBinder` globals.
    #[must_use]
    pub fn type_bindings_map() -> AliasedTypeBindings {
        let mut map: AliasedTypeBindings = HashMap::new();

        let mut single_type_bindings = IndexMap::new();
        single_type_bindings.insert(
            BindingPath::new(),
            TypeBindingDesc {
                dtype: TypeBindingDataType::Int,
                span: Span { start: 0, end: 0 },
            },
        );

        let mut record_type_bindings = IndexMap::new();
        record_type_bindings.insert(
            BindingPath::new(),
            TypeBindingDesc {
                dtype: TypeBindingDataType::Record,
                span: Span { start: 0, end: 0 },
            },
        );
        record_type_bindings.insert(
            BindingPath::with_segments(vec![BindingPathSegment::Field("id".to_string())]),
            TypeBindingDesc {
                dtype: TypeBindingDataType::Int,
                span: Span { start: 0, end: 0 },
            },
        );

        let mut list_type_bindings = IndexMap::new();
        list_type_bindings.insert(
            BindingPath::new(),
            TypeBindingDesc {
                dtype: TypeBindingDataType::List,
                span: Span { start: 0, end: 0 },
            },
        );
        list_type_bindings.insert(
            BindingPath::with_segments(vec![BindingPathSegment::AbstractIndex]),
            TypeBindingDesc {
                dtype: TypeBindingDataType::Int,
                span: Span { start: 0, end: 0 },
            },
        );

        let mut data_slot_bindings = IndexMap::new();
        data_slot_bindings.insert(
            BindingPath::new(),
            TypeBindingDesc {
                dtype: TypeBindingDataType::List,
                span: Span { start: 0, end: 0 },
            },
        );
        data_slot_bindings.insert(
            BindingPath::with_segments(vec![BindingPathSegment::AbstractIndex]),
            TypeBindingDesc {
                dtype: TypeBindingDataType::Record,
                span: Span { start: 0, end: 0 },
            },
        );
        data_slot_bindings.insert(
            BindingPath::with_segments(vec![
                BindingPathSegment::AbstractIndex,
                BindingPathSegment::Field("id".to_string()),
            ]),
            TypeBindingDesc {
                dtype: TypeBindingDataType::Int,
                span: Span { start: 0, end: 0 },
            },
        );
        data_slot_bindings.insert(
            BindingPath::with_segments(vec![
                BindingPathSegment::AbstractIndex,
                BindingPathSegment::Field("name".to_string()),
            ]),
            TypeBindingDesc {
                dtype: TypeBindingDataType::Str,
                span: Span { start: 0, end: 0 },
            },
        );

        map.insert(
            "SingleType".to_string(),
            TypeBinding::with(&single_type_bindings),
        );
        map.insert(
            "RecordType".to_string(),
            TypeBinding::with(&record_type_bindings),
        );
        map.insert(
            "ListType".to_string(),
            TypeBinding::with(&list_type_bindings),
        );
        map.insert("Data".to_string(), TypeBinding::with(&data_slot_bindings));

        map
    }

    // ==================================================================
    //
    // TYPE BINDER END
    //
    // ==================================================================

    // ==================================================================
    //
    // DATA UTILS START
    //
    // ==================================================================

    pub mod csv {
        #[must_use]
        pub fn build_header(index: usize) -> String {
            format!("n{index}")
        }

        pub fn build(rows: &Vec<&Vec<&str>>) -> String {
            let head: Vec<String> = (0..rows[0].len()).map(build_header).collect();
            let mut final_str = head.join(",");
            for row in rows {
                final_str = format!("{}\n{}", final_str, row.join(","));
            }
            final_str
        }
    }

    // ==================================================================
    //
    // DATA UTILS END
    //
    // ==================================================================

    // ==================================================================
    //
    // MISC START
    //
    // ==================================================================

    #[must_use]
    pub fn span() -> Span {
        Span { start: 0, end: 0 }
    }

    // ==================================================================
    //
    // MISC END
    //
    // ==================================================================
}
