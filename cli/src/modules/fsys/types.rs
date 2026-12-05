#[derive(Debug, PartialEq)]
pub enum FSysErr {
    R { msg: String, path: String },
    W { msg: String, path: String },
}

#[derive(PartialEq, Debug)]
pub struct FileDescriptor<T> {
    pub path: String,
    pub contents: T,
}
