#[derive(Debug, PartialEq)]
pub struct InvalidArg {
    pub arg_name: String,
    pub provided: String,
    pub expected: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub enum ConfErr {
    ExtInvalid(String),
    ArgInvalid(InvalidArg),
    ArgRequired(String),
}

#[derive(Debug, PartialEq)]
pub enum ConfDataType {
    Csv,
}

#[derive(Debug, PartialEq)]
pub struct ConfDataDesc {
    pub path: String,
    pub ty: ConfDataType,
}

#[derive(Debug, PartialEq)]
pub struct ModeRunConf {
    pub source_code_path: String,
    pub data_desc: ConfDataDesc,
    pub data_schema_path: String,
    pub print_bytecode: bool,
    pub output_path: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct ModeBuildConf {
    pub source_code_path: String,
    pub data_schema_path: String,
    pub executable_output_path: String,
}

#[derive(Debug, PartialEq)]
pub struct ModeExecConf {
    pub executable_path: String,
    pub data_desc: ConfDataDesc,
}

#[derive(Debug, PartialEq)]
pub struct ModeValidateConf {
    pub data_desc: ConfDataDesc,
    pub data_schema_path: String,
}
