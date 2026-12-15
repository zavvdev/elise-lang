use std::collections::HashMap;

use indexmap::IndexMap;

use elise_shared_types::{Name, Span};
use getset::CopyGetters;

use crate::binding_path::BindingPath;

pub type TypeBindingMap = IndexMap<BindingPath, TypeBindingDesc>;

/// This data structure is a flat representation of a type annotation.
///
/// For example, let's say we define this type annotation:
///
/// .typedef (User :Record<{
///                         id   :Int
///                         name :Str}>)
///
/// Instead of representing User type as struct with nested nodes,
/// like we do for Ast and `AAst` nodes, we flatten it into an `IndexMap`
/// where each key is a path to the type descriptor
/// (see `TypeBindingMap` type above).
///
/// So in this case our User type alias will be associated with the
/// next `TypeBinding`:
///
/// `IndexMap` {
///     [] => Record
///     [Field("id")] => Int
///     [Field("name")] => Str
/// }
///
/// This gives us a better way of type validation, because we don't need
/// to recurse into the nested nodes, and it also simplifies type access.
/// For example, anyone who has a `BindingPath`, can try to resolve the type
/// by accessing it from this `IndexMap`.
#[derive(Debug, PartialEq, Clone)]
pub struct TypeBinding {
    pub map: TypeBindingMap,
}

impl Default for TypeBinding {
    fn default() -> Self {
        Self::new()
    }
}

impl TypeBinding {
    #[must_use]
    pub fn new() -> Self {
        Self {
            map: IndexMap::new(),
        }
    }

    #[must_use]
    pub fn with(map: &TypeBindingMap) -> Self {
        Self { map: map.clone() }
    }

    /// Creates a binding to a single type.
    /// Ex:
    /// [] => Int
    #[must_use]
    pub fn new_single_binding(dtype: TypeBindingDataType, span: Span) -> Self {
        let mut map = IndexMap::new();
        map.insert(BindingPath::new(), TypeBindingDesc { dtype, span });
        Self { map }
    }

    /// Removes `binding_path_prefix` from each path segment inside self.map.
    /// Used for building return types of functions that access some data and
    /// returns a new set of data that is accesses.
    ///
    /// Ex:
    /// .get(@data, 0)
    /// Function .get accesses data from the @data slot on index 0, so the return
    /// type must be a type binding where its binding path segments start from 0.
    /// Let's say, that we have this binding for @data:
    /// [`AbstractIndex`, Field("email")]
    /// Since we access index 0, then .get must return the next binding path:
    /// [Field("email")].
    #[must_use]
    pub fn strip_binding_paths_by_prefix(&self, binding_path_prefix: &BindingPath) -> Self {
        let mut new_map = IndexMap::new();

        for (key, value) in &self.map {
            if let Some(next_key) = key.strip(binding_path_prefix) {
                new_map.insert(next_key, value.clone());
            }
        }

        Self { map: new_map }
    }

    /// Gets a descriptor by using the root (empty) path and returns its data type.
    #[must_use]
    pub fn as_data_type(&self) -> Option<TypeBindingDataType> {
        self.map
            .get(&BindingPath::new())
            .map(|root| root.dtype.clone())
    }
}

// We keep this enum separately from data_bindings
// because data types for data bindings need to carry
// data inside each enum variant.
#[derive(Debug, PartialEq, Clone)]
pub enum TypeBindingDataType {
    Int,
    Str,
    List,
    Record,
}
impl TypeBindingDataType {
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Int => Name::TYPE_ANNOT__INT,
            Self::Str => Name::TYPE_ANNOT__STR,
            Self::List => Name::TYPE_ANNOT__LIST,
            Self::Record => Name::TYPE_ANNOT__RECORD,
        }
    }
}

#[derive(Debug, PartialEq, Clone, CopyGetters)]
pub struct TypeBindingDesc {
    pub dtype: TypeBindingDataType,

    #[getset(get_copy = "pub")]
    pub span: Span,
}

/// Each key is an alias that was created by .typedef function.
/// For example:
///
/// .typedef (User :Record<{
///                         id   :Int
///                         name :Str}>)
///
/// In this case, the key is "User" string and the value is
/// `TypeBinding` that represents this type alias.
pub type AliasedTypeBindings = HashMap<String, TypeBinding>;
