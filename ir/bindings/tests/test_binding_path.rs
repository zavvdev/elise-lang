use elise_ir_bindings::binding_path::{BindingPath, BindingPathSegment};

mod common;

// ==================================================================
// default START
// ==================================================================

#[test]
fn should_create_default_path() {
    let path = BindingPath::default();
    assert_eq!(path, BindingPath(vec![]));
}

// ==================================================================
// default END
// ==================================================================

// ==================================================================
// from START
// ==================================================================

#[test]
fn should_create_with_initial_segments() {
    let path = BindingPath::from(vec![BindingPathSegment::AbstractIndex]);
    assert_eq!(path, BindingPath(vec![BindingPathSegment::AbstractIndex]));
}

// ==================================================================
// from END
// ==================================================================

// ==================================================================
// push START
// ==================================================================

#[test]
fn should_push_new_path_segment() {
    let mut path = BindingPath::new();
    assert_eq!(path, BindingPath(vec![]));
    path.push(BindingPathSegment::Field("test".to_string()));
    assert_eq!(
        path,
        BindingPath(vec![BindingPathSegment::Field("test".to_string())])
    );
}

// ==================================================================
// push END
// ==================================================================

// ==================================================================
// pop START
// ==================================================================

#[test]
fn should_pop_last_segment() {
    let mut path = BindingPath::new();
    path.push(BindingPathSegment::Field("test".to_string()));
    assert_eq!(
        path,
        BindingPath(vec![BindingPathSegment::Field("test".to_string())])
    );
    path.pop();
    assert_eq!(path, BindingPath(vec![]));
}

// ==================================================================
// pop END
// ==================================================================

// ==================================================================
// as_string START
// ==================================================================

#[test]
fn should_return_segments_as_string() {
    let mut path = BindingPath::new();
    path.push(BindingPathSegment::Field("test".to_string()));
    path.push(BindingPathSegment::AbstractIndex);
    path.push(BindingPathSegment::Index(0));
    assert_eq!(
        path.as_string(),
        "[Field(\"test\"), AbstractIndex, Index(0)]"
    );
}

// ==================================================================
// as_string END
// ==================================================================

// ==================================================================
// prepend START
// ==================================================================

#[test]
fn should_prepend_paths() {
    let prepend_path = BindingPath::from(vec![BindingPathSegment::Index(1)]);

    let to_path = BindingPath::from(vec![
        BindingPathSegment::Field("test".to_string()),
        BindingPathSegment::AbstractIndex,
    ]);

    let new_path = BindingPath::from(vec![
        BindingPathSegment::Index(1),
        BindingPathSegment::Field("test".to_string()),
        BindingPathSegment::AbstractIndex,
    ]);

    assert_eq!(
        BindingPath::prepend(&prepend_path, &to_path),
        Some(new_path)
    );
}

// ==================================================================
// prepend END
// ==================================================================

// ==================================================================
// strip START
// ==================================================================

#[test]
fn should_return_none_if_prefix_not_found() {
    let path = BindingPath::from(vec![BindingPathSegment::Field("id".to_string())]);
    let prefix = vec![BindingPathSegment::AbstractIndex];
    assert_eq!(path.strip(&BindingPath(prefix)), None);
}

#[test]
fn should_strip_prefix() {
    let path = BindingPath::from(vec![
        BindingPathSegment::AbstractIndex,
        BindingPathSegment::Field("id".to_string()),
    ]);
    let prefix = BindingPath::from(vec![BindingPathSegment::AbstractIndex]);
    assert_eq!(
        path.strip(&prefix),
        Some(BindingPath::from(vec![BindingPathSegment::Field(
            "id".to_string()
        )]))
    );
}

// ==================================================================
// strip END
// ==================================================================

// ==================================================================
// indexes_into_abstract START
// ==================================================================

#[test]
fn should_replace_index_segments_with_abstract_indexes() {
    let path = BindingPath::from(vec![
        BindingPathSegment::Index(0),
        BindingPathSegment::Field("names".to_string()),
        BindingPathSegment::Index(1),
    ]);

    let expected_result = BindingPath::from(vec![
        BindingPathSegment::AbstractIndex,
        BindingPathSegment::Field("names".to_string()),
        BindingPathSegment::AbstractIndex,
    ]);

    assert_eq!(path.indexes_into_abstract().unwrap(), expected_result,);
}

#[test]
fn should_return_none_if_no_index_segments_found() {
    let path = BindingPath::from(vec![BindingPathSegment::AbstractIndex]);
    assert_eq!(path.indexes_into_abstract(), None,);
}

// ==================================================================
// indexes_into_abstract END
// ==================================================================
