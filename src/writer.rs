use crate::memory::InMemoryBuffer;
use crate::record::{TFRecordFooter, TFRecordHeader};
use crate::stream::Compression;
use crate::stream::output::TFRecordOutputStream;
use crate::utils;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyAny, PyBytes, PyType};
use scroll::Pwrite;
use scroll::ctx::SizeWith;
use std::fs::File;
use std::io::{Cursor, Write};
use std::sync::{Arc, RwLock};

enum Target {
    File(String),
    Buffer(Py<PyAny>, Arc<RwLock<Cursor<Vec<u8>>>>),
}

enum TargetStream {
    File(TFRecordOutputStream<File>),
    Buffer(TFRecordOutputStream<InMemoryBuffer>),
}

#[pyclass(module = "tfrecord")]
pub struct TFRecordWriter {
    target: Target,
    compression: Option<Compression>,
    stream: Option<TargetStream>,
}

#[pymethods]
impl TFRecordWriter {
    const ENDIANNESS: scroll::Endian = scroll::Endian::Little;

    #[new]
    #[pyo3(signature = (filepath_or_buffer, compression = None))]
    fn new(
        filepath_or_buffer: &Bound<'_, PyAny>,
        compression: Option<&Compression>,
    ) -> PyResult<Self> {
        if let Ok(path) = filepath_or_buffer.extract::<String>() {
            Ok(Self {
                target: Target::File(path),
                compression: compression.cloned(),
                stream: None,
            })
        } else if filepath_or_buffer.hasattr("read")? {
            Ok(Self {
                target: Target::Buffer(
                    filepath_or_buffer.clone().unbind(),
                    Arc::new(RwLock::new(Cursor::new(Vec::new()))),
                ),
                compression: compression.cloned(),
                stream: None,
            })
        } else {
            Err(PyValueError::new_err(
                "Argument must be file path or buffer object",
            ))
        }
    }

    pub fn open(&mut self) -> PyResult<()> {
        self.stream = Some(match &self.target {
            Target::File(path) => TargetStream::File(TFRecordOutputStream::new(
                File::create(path)?,
                self.compression.as_ref(),
            )),
            Target::Buffer(_, buffer) => TargetStream::Buffer(TFRecordOutputStream::new(
                InMemoryBuffer::new(buffer.clone()),
                self.compression.as_ref(),
            )),
        });
        Ok(())
    }

    pub fn write(&mut self, data: &[u8]) -> PyResult<()> {
        if let Some(target_stream) = &mut self.stream {
            let header = TFRecordHeader::new(
                data.len() as u64,
                match Self::ENDIANNESS {
                    scroll::Endian::Big => utils::calculate_masked_crc32(&data.len().to_be_bytes()),
                    scroll::Endian::Little => {
                        utils::calculate_masked_crc32(&data.len().to_le_bytes())
                    }
                },
            );
            let footer = TFRecordFooter::new(utils::calculate_masked_crc32(data));
            let mut buf = vec![
                0;
                TFRecordHeader::size_with(&Self::ENDIANNESS)
                    + std::mem::size_of::<u8>() * data.len()
                    + TFRecordFooter::size_with(&Self::ENDIANNESS)
            ];

            let mut offset = 0;
            buf.gwrite_with(header, &mut offset, Self::ENDIANNESS)
                .map_err(|err| PyValueError::new_err(err.to_string()))?;
            buf.gwrite_with(data, &mut offset, ())
                .map_err(|err| PyValueError::new_err(err.to_string()))?;
            buf.gwrite_with(footer, &mut offset, Self::ENDIANNESS)
                .map_err(|err| PyValueError::new_err(err.to_string()))?;
            match target_stream {
                TargetStream::File(stream) => stream.write_all(&buf)?,
                TargetStream::Buffer(stream) => stream.write_all(&buf)?,
            };
        }
        Ok(())
    }

    pub fn flush(&mut self) -> PyResult<()> {
        if let Some(target_stream) = &mut self.stream {
            match target_stream {
                TargetStream::File(stream) => stream.flush()?,
                TargetStream::Buffer(stream) => {
                    stream.flush()?;
                    if let Target::Buffer(py_buffer, buffer) = &self.target {
                        Python::attach(|py| -> PyResult<()> {
                            let py_buffer = py_buffer.bind(py);
                            if let Ok(write_method) = py_buffer.getattr("write") {
                                let py_bytes =
                                    PyBytes::new(py, buffer.write().unwrap().get_ref().as_slice());
                                write_method.call1((py_bytes,))?;
                            }
                            Ok(())
                        })?;
                    }
                }
            }
        }
        Ok(())
    }

    fn __enter__(mut slf: PyRefMut<Self>) -> PyResult<PyRefMut<Self>> {
        slf.open()?;
        Ok(slf)
    }

    fn __exit__<'py>(
        &mut self,
        _exc_type: Option<Bound<'py, PyType>>,
        _exc_value: Option<Bound<'py, PyAny>>,
        _traceback: Option<Bound<'py, PyAny>>,
    ) -> PyResult<bool> {
        self.flush()?;
        self.stream = None;
        Ok(false)
    }
}
