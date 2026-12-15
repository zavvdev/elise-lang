use std::ops::Deref;

#[derive(Debug, Eq, Hash, PartialEq, Clone)]
pub enum BindingPathSegment {
    // Represents any index. For example, when we want to
    // build a schema binding path, we don't need to describe
    // what type each list element has, we can just say that if
    // our list is a list of integers, then any index points to
    // some data with type Int.
    AbstractIndex,

    // Specific index.
    Index(usize),

    // Any field like dict key.
    Field(String),
}
impl BindingPathSegment {
    #[must_use]
    pub fn as_string(&self) -> String {
        match self {
            BindingPathSegment::AbstractIndex => "AbstractIndex".to_string(),
            BindingPathSegment::Field(name) => format!("Field(\"{name}\")"),
            BindingPathSegment::Index(idx) => format!("Index({idx})"),
        }
    }
}

/// Data structure that allows us to represent a path to follow
/// in order to get some data. In our case we can use it to
/// describe a path to type descriptors or data itself.
///
/// Internal representation uses a Vector of path segments.
///
/// This data structure was created specifically for cases
/// when we use expressions that extract some data, for example:
/// .get(@data, "name")
/// In this case we can say that path is [Field("name")].
///
/// This data structure is intended to be used for schema binding
/// and data binding, where former is used at compilation stage,
/// and latter is used at runtime stage.
#[derive(Debug, Eq, Hash, PartialEq, Clone)]
pub struct BindingPath(pub Vec<BindingPathSegment>);

// Implementing Deref gives us an ability to extract
// the underlying vector in order to use .iter(), .len(),
// .first etc without implementing their traits separately
// (like Index trait or IntoIterator). So we have all native
// Vec methods for free.
impl Deref for BindingPath {
    type Target = [BindingPathSegment];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Default for BindingPath {
    fn default() -> Self {
        Self::new()
    }
}

impl BindingPath {
    #[must_use]
    pub fn new() -> Self {
        Self(vec![])
    }

    /// Allows to create a new `BindingPath` with initial segments.
    #[must_use]
    pub fn from(segments: Vec<BindingPathSegment>) -> Self {
        Self(segments)
    }

    pub fn push(&mut self, segment: BindingPathSegment) {
        self.0.push(segment);
    }

    pub fn pop(&mut self) -> Option<BindingPathSegment> {
        if !self.0.is_empty() {
            return self.0.pop();
        }
        None
    }

    /// Merges two paths into a new one. All segments from `prepend_path` go
    /// to the very beginning, and the rest of the `to_path` goes after.
    ///
    /// Ex:
    /// `prepend_path`: [`AbstractIndex`]
    /// `to_path`: [Field("id")]
    /// result: [`AbstractIndex`, Field("id")]
    ///
    /// We use it for building a new binding paths when we need to merge
    /// type definitions like:
    /// .typedef (User :Record<{ "id" :Int }>)
    /// .typedef (Data :List<User>)
    /// So in this case Data type must include User type binding
    /// as well.
    #[must_use]
    pub fn prepend(prepend_path: &Self, to_path: &Self) -> Option<Self> {
        let new_path_len = prepend_path.len().checked_add(to_path.len())?;
        let mut new_path = Vec::with_capacity(new_path_len);
        new_path.extend_from_slice(prepend_path);
        new_path.extend_from_slice(to_path);
        Some(Self(new_path))
    }

    /// Removes `prefix_path` from itself.
    ///
    /// Ex:
    /// self: [Field("users"), `AbstractIndex`, Field("id")]
    /// prefix: [Field("users"), `AbstractIndex`]
    /// result: [Field("id")]
    ///
    /// We use it for narrowing down binding paths
    /// after we access data and return a reference to
    /// another data being accessed.
    ///
    /// Ex:
    /// .get(@data, 0)
    /// After this data access, we return a new binding
    /// that have its root shifted to `AbstractIndex`.
    #[must_use]
    pub fn strip(&self, prefix_path: &Self) -> Option<Self> {
        if let Some(rest) = self.strip_prefix(&prefix_path.0[..]) {
            return Some(Self::from(rest.to_vec()));
        }
        None
    }

    /// Searches for all `BindingPathSegment::Index(n)` variants
    /// and replaces them with `BindingPathSegment::AbstractIndex`.
    /// We use it for validating data against schema.
    /// Returns None if the path doesn't have any Index variants
    /// so there is nothing to replace.
    #[must_use]
    pub fn indexes_into_abstract(&self) -> Option<Self> {
        if !self
            .0
            .iter()
            .any(|segment| matches!(segment, BindingPathSegment::Index(..)))
        {
            return None;
        }

        Some(Self(
            self.0
                .iter()
                .map(|segment| match segment {
                    BindingPathSegment::Index(..) => BindingPathSegment::AbstractIndex,
                    other => other.clone(),
                })
                .collect(),
        ))
    }

    #[must_use]
    pub fn as_string(&self) -> String {
        format!(
            "[{}]",
            self.0
                .iter()
                .map(BindingPathSegment::as_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}
