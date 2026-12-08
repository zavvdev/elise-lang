mod common;

use elise_frontend_data::adapter::DataAdapter;
use elise_frontend_data::csv::{csv_data_adapter::CsvDataAdapter, csv_data_parser::CsvDataParser};
use elise_test_utils::test_utils;

#[test]
fn should_translate_csv_into_source_code() {
    let row1 = vec!["42", "1.2", "null", "false", "\"hello\"", "False", "NULL"];
    let row2 = vec!["43", "1.3", "null", "true", "\"world\"", "TRUE", "Null"];
    let csv = test_utils::csv::build(&vec![&row1, &row2]);
    let parsed = CsvDataParser::new(&csv.as_bytes()).parse().unwrap();
    let adapted = CsvDataAdapter::translate(&parsed);
    let expected = r#"[{"n0" 42 "n1" 1.2 "n2" null "n3" false "n4" "hello" "n5" false "n6" null } {"n0" 43 "n1" 1.3 "n2" null "n3" true "n4" "world" "n5" true "n6" null } ]"#;
    assert_eq!(String::from_utf8(adapted).unwrap(), expected);
}

#[test]
fn should_escape_special_chars() {
    let row1 = vec![r##"hello "world""##, r##"\"hello\""##];
    let csv = test_utils::csv::build(&vec![&row1]);
    let parsed = CsvDataParser::new(&csv.as_bytes()).parse().unwrap();
    let adapted = CsvDataAdapter::translate(&parsed);
    let expected = r#"[{"n0" "hello \"world\"" "n1" "\\\"hello\\\"" } ]"#;
    assert_eq!(String::from_utf8(adapted).unwrap(), expected);
}
