use crate::memory::InMemoryBuffer;
use crate::record::{TFRecordFooter, TFRecordHeader};
use crate::stream::Compression;
use crate::stream::input::TFRecordInputStream;
use crate::utils;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyType;
use scroll::IOread;
use std::fs::File;
use std::io::{Cursor, Read};
use std::sync::{Arc, RwLock};

enum Target {
    File(String),
    Buffer(Py<PyAny>),
}

enum TargetStream {
    File(TFRecordInputStream<File>),
    Buffer(TFRecordInputStream<InMemoryBuffer>),
}

#[pyclass(module = "tfrecord")]
pub struct TFRecordReader {
    target: Target,
    compression: Option<Compression>,
    stream: Option<TargetStream>,
}

#[pymethods]
impl TFRecordReader {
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
        } else if filepath_or_buffer.hasattr("getvalue")? {
            Ok(Self {
                target: Target::Buffer(filepath_or_buffer.clone().unbind()),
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
            Target::File(path) => TargetStream::File(TFRecordInputStream::new(
                File::open(path)?,
                self.compression.as_ref(),
            )),
            Target::Buffer(py_buffer) => {
                let buffer = Python::attach(|py| -> PyResult<Vec<u8>> {
                    Ok(py_buffer
                        .call_method0(py, "getvalue")?
                        .extract::<Vec<u8>>(py)?
                        .to_vec())
                })?;
                TargetStream::Buffer(TFRecordInputStream::new(
                    InMemoryBuffer::new(Arc::new(RwLock::new(Cursor::new(buffer)))),
                    self.compression.as_ref(),
                ))
            }
        });
        Ok(())
    }

    pub fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    pub fn __next__(mut slf: PyRefMut<'_, Self>) -> PyResult<Option<Vec<u8>>> {
        if let Some(stream) = &mut slf.stream {
            let header = match stream {
                TargetStream::File(stream) => {
                    stream.ioread_with::<TFRecordHeader>(Self::ENDIANNESS)
                }
                TargetStream::Buffer(stream) => {
                    stream.ioread_with::<TFRecordHeader>(Self::ENDIANNESS)
                }
            };
            if let Err(e) = header {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    return Ok(None);
                }
                return Err(PyValueError::new_err(format!(
                    "Error reading header: {}",
                    e
                )));
            }
            let header = header.unwrap();
            let actual_length_crc32 = match Self::ENDIANNESS {
                scroll::Endian::Big => utils::calculate_masked_crc32(&header.length.to_be_bytes()),
                scroll::Endian::Little => {
                    utils::calculate_masked_crc32(&header.length.to_le_bytes())
                }
            };
            if header.length_crc32 != actual_length_crc32 {
                return Err(PyValueError::new_err("Record length CRC32 mismatch"));
            }

            let mut data = vec![0; header.length as usize];
            match stream {
                TargetStream::File(stream) => stream.read_exact(&mut data)?,
                TargetStream::Buffer(stream) => stream.read_exact(&mut data)?,
            }

            let footer = match stream {
                TargetStream::File(stream) => {
                    stream.ioread_with::<TFRecordFooter>(Self::ENDIANNESS)?
                }
                TargetStream::Buffer(stream) => {
                    stream.ioread_with::<TFRecordFooter>(Self::ENDIANNESS)?
                }
            };
            let actual_data_crc32 = utils::calculate_masked_crc32(&data);
            if footer.data_crc32 != actual_data_crc32 {
                return Err(PyValueError::new_err("Record data CRC32 mismatch"));
            }

            Ok(Some(data))
        } else {
            Err(PyValueError::new_err("File is not opened"))
        }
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
        self.stream = None;
        Ok(false)
    }
}
