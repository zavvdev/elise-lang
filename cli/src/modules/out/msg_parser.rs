use elise::ParserErr;

use crate::out::config::ErrCategory;
use crate::out::utils::{self, print_source_code_slice};
use crate::out::utils::{get_source_code_slice, print_err_source_code_pos};

pub fn print_err(parser_err: &ParserErr, source_code: Option<&[u8]>, filename: Option<&str>) {
    use ParserErr::{
        EmptyGeneric, EmptyRecord, InvalDictPair, InvalFnName, InvalGenericTypeAnnot, InvalNum,
        InvalStr, MissingCallParens, UnexpDictKey, UnexpEoDict, UnexpEoFn, UnexpEoGeneric,
        UnexpEoList, UnexpListItem, UnexpTok, UntermDelim, UntermStr,
    };

    let (message, info) = match parser_err {
        UnexpTok(err_info) => ("Unexpected token", err_info),
        UnexpEoList(err_info) => ("Unexpected end of list", err_info),
        UnexpEoGeneric(err_info) => ("Unexpected end of generic", err_info),
        UnexpEoDict(err_info) => ("Unexpected end of dictionary", err_info),
        UnexpEoFn(err_info) => ("Unexpected end of function", err_info),
        UnexpDictKey(err_info) => ("Unexpected dictionary key. Keys must be strings", err_info),
        UnexpListItem(err_info) => (
            "Unexpected list item. List can contain only expressions",
            err_info,
        ),

        InvalNum(err_info) => ("Invalid number", err_info),
        InvalStr(err_info) => (
            "Invalid string. String must be a valid UTF-8 character sequence",
            err_info,
        ),
        InvalDictPair(err_info) => ("Invalid dictionary key-value pair", err_info),
        InvalFnName(err_info) => (
            "Invalid function name. Function names must start with a letter and may only contain letters, digits, '-', '?', '!' and '_'",
            err_info,
        ),
        InvalGenericTypeAnnot(err_info) => (
            r#"Invalid generic type annotation. Generic can only contain either a type alias (:List<:Int>), or a record type literal (:Record<{ "id" :Int }>"#,
            err_info,
        ),

        EmptyGeneric(err_info) => ("Generic cannot be empty", err_info),
        EmptyRecord(err_info) => (
            "Record type literal must contain at least one key-value pair",
            err_info,
        ),

        UntermStr(err_info) => ("Unclosed string", err_info),
        UntermDelim(err_info) => ("Unclosed delimiter", err_info),
        MissingCallParens(err_info) => ("Missing parentheses in call expression", err_info),
    };

    utils::print_err(ErrCategory::SYNTAX, Some(parser_err.code()), message);

    if let Some(source_code) = source_code
        && let Some(code) = get_source_code_slice(source_code, info.pos)
    {
        if let Some(filename) = filename {
            print_err_source_code_pos(code.pos, filename);
        }
        print_source_code_slice(&code.slice, code.pos.col);
    }
}
