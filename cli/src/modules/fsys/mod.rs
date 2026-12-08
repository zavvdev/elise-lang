//! # File system module
//!
//! This module is an abstraction around file system
//! which exposes functions that can be useful for
//! preparing program for running or handling
//! program output.

pub mod types;

use crate::modules::fsys::types::{FSysErr, FileDescriptor};
use std::fs;

/// # Errors
///
/// Will return `FSysErr` if unable to read a file on `path`.
pub fn read_file_bytes(path: &str) -> Result<FileDescriptor<Vec<u8>>, FSysErr> {
    match fs::read(path) {
        Ok(contents) => Ok(FileDescriptor {
            path: path.to_string(),
            contents,
        }),
        Err(e) => Err(FSysErr::R {
            msg: e.to_string(),
            path: path.to_string(),
        }),
    }
}

/// # Errors
///
/// Will return `FSysErr` if unable to write `contents` to the file
/// on `path`.
pub fn write_file(path: &str, contents: &str) -> Result<(), FSysErr> {
    match fs::write(path, contents) {
        Err(err) => Err(FSysErr::W {
            msg: err.to_string(),
            path: path.to_string(),
        }),
        _ => Ok(()),
    }
}

// ==================================================================
//
// TESTS START
//
// ==================================================================

#[cfg(test)]
mod tests {
    // We need to use this crate here in order to make these tests run in serial order.
    // If we run them in parallel, we might end up in a situation when our tests
    // that expect some file to not be created has already been created by another test.
    use crate::modules::fsys;
    use crate::modules::fsys::types::{FSysErr, FileDescriptor};
    use serial_test::serial;
    use std::fs;
    use std::path::Path;

    #[test]
    #[serial]
    fn read_file_bytes_should_read_successfully() {
        let file_name = "test.eli";
        let contents = "abc";

        fs::write(file_name, contents).expect("Cannot create test file");
        let result = fsys::read_file_bytes(file_name);

        assert_eq!(
            result,
            Ok(FileDescriptor {
                path: file_name.to_string(),
                contents: vec![97, 98, 99],
            })
        );
        fs::remove_file(file_name).expect("Failed to delete test file");
    }

    #[test]
    #[serial]
    fn read_file_bytes_should_return_error_if_not_found() {
        let file_name = "test.eli";
        let result = fsys::read_file_bytes(file_name);
        assert_eq!(
            result,
            Err(FSysErr::R {
                msg: "No such file or directory (os error 2)".to_string(),
                path: file_name.to_string(),
            })
        );
    }

    #[test]
    #[serial]
    fn write_file_writes_to_new_file() {
        let file_name = "test.eli";
        let contents = ".declare(PI 3.14)\n.add(2 + PI)\n";
        let result = fsys::write_file(file_name, contents);
        assert_eq!(result, Ok(()));
        assert!(Path::new(file_name).exists());
        fs::remove_file(file_name).expect("Failed to delete test file");
    }

    #[test]
    #[serial]
    fn write_file_writes_to_existing_file() {
        let file_name = "test.eli";
        let contents = ".declare(PI 3.14)\n.add(2 + PI)\n";
        fs::write(file_name, "").expect("Cannot write test file #1");
        let result = fsys::write_file(file_name, contents);
        assert_eq!(result, Ok(()));
        fs::remove_file(file_name).expect("Failed to delete test file");
    }
}

// ==================================================================
//
// TESTS END
//
// ==================================================================
