use elise_shared_proc_macros::EnumDelegate;
use elise_shared_types::{Name, Span};
use getset::CopyGetters;
use indexmap::IndexMap;

use crate::binding_path::BindingPath;

// We use `IndexMap` here in order to preserve insertion order since this
// map is used for data validation where we iterate over each entry.
// So using `HashMap` would give us undeterministic errors (if any) between
// runs because data order changes.
pub type DataBindingMap = IndexMap<BindingPath, DataBindingDesc>;

/// This data structure is a flat representation of a data.
///
/// For example, let's say we have this data structure:
///
/// { "id" 123, "name" "John" }
///
/// Instead of representing it as dict with nested nodes, like we do
/// for Ast and `AAst` nodes, we flatten it into an `IndexMap` where each key
/// is a path to the data descriptor (see `DataBindingMap` type above).
///
/// So in this case our dict will look like this:
///
/// `IndexMap` {
///     [Root] => Record
///     [Root, Field("id")] => 123
///     [Root, Field("name")] => "John"
/// }
///
/// This gives us a better way of type validation, and data access because
/// we don't need to recurse into the nested nodes. For example, anyone who
/// has a `BindingPath`, can try to get a data by accessing it from this `IndexMap`.
#[derive(Debug, PartialEq, Clone)]
pub struct DataBinding {
    pub map: DataBindingMap,
}

impl Default for DataBinding {
    fn default() -> Self {
        Self::new()
    }
}

impl DataBinding {
    #[must_use]
    pub fn new() -> Self {
        Self {
            map: IndexMap::new(),
        }
    }
}

#[derive(Debug, PartialEq, Clone, EnumDelegate)]
#[enum_delegate(
    fn span(&self) -> Span;
)]
pub enum DataBindingDesc {
    Int(DataBindingDescPrim),
    Str(DataBindingDescPrim),
    List(DataBindingDescList),
    Dict(DataBindingDescDict),
    // NOTE: Our current implementation does not support
    // a case when we have a data structure like:
    //
    // {
    //    "id"   123,
    //    "name" .get(@data 0 "name")
    // }
    //
    // where "name" field is bound to a dynamic value,
    // which means that we cannot bind "name" to a data
    // ahead of time. If we decide to support this feature
    // in the future, I think we could add another variant
    // here that holds a reference to AAst node performing
    // a dynamic data access. But since ir/aast already
    // depends on ir/bindings, we might need to introduce
    // something in between in order to avoid circular deps.
}
impl DataBindingDesc {
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Int(_) => Name::TYPE_ANNOT__INT.to_string(),
            Self::Str(_) => Name::TYPE_ANNOT__STR.to_string(),
            Self::List(_) => Name::TYPE_ANNOT__LIST.to_string(),
            Self::Dict(_) => Name::TYPE_ANNOT__RECORD.to_string(),
        }
    }
}

#[derive(Debug, PartialEq, Clone, CopyGetters)]
pub struct DataBindingDescPrim {
    pub value: String,

    #[getset(get_copy = "pub")]
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone, CopyGetters)]
pub struct DataBindingDescList {
    // Making it Option since there might be a case in the future
    // where we can have a list with dynamic values which amount
    // is unknown ahead of time.
    pub size: Option<usize>,

    #[getset(get_copy = "pub")]
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone, CopyGetters)]
pub struct DataBindingDescDict {
    #[getset(get_copy = "pub")]
    pub span: Span,
}
