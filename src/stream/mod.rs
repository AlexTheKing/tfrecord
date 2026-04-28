pub mod input;
pub mod output;

use pyo3::prelude::*;

#[pyclass(module = "tfrecord")]
#[derive(PartialEq, Eq, Hash, Clone)]
pub enum Compression {
    Zlib,
    Gzip,
    Snappy,
}
