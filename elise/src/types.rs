pub enum Data<'a> {
    Csv(&'a [u8]),
}

pub enum Code<'a> {
    Source(&'a [u8]),
    Schema(&'a [u8]),
}
