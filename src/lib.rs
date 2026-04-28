mod memory;
mod reader;
mod record;
mod stream;
mod utils;
mod writer;

#[pyo3::pymodule]
mod tfrecord {
    #[pymodule_export]
    use super::reader::TFRecordReader;
    #[pymodule_export]
    use super::stream::Compression;
    #[pymodule_export]
    use super::writer::TFRecordWriter;
}
