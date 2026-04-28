use crate::stream::Compression;
use flate2::write::{GzEncoder, ZlibEncoder};
use snap::write::FrameEncoder;
use std::io::{BufWriter, Result, Write};

enum InnerEncoder<W: Write> {
    Zlib(BufWriter<ZlibEncoder<W>>),
    Gzip(BufWriter<GzEncoder<W>>),
    Snappy(FrameEncoder<W>),
    None(BufWriter<W>),
}

pub struct TFRecordOutputStream<W: Write> {
    inner: InnerEncoder<W>,
}

impl<W: Write> TFRecordOutputStream<W> {
    pub fn new(writer: W, compression: Option<&Compression>) -> Self {
        Self {
            inner: match compression {
                Some(Compression::Zlib) => InnerEncoder::Zlib(BufWriter::new(ZlibEncoder::new(
                    writer,
                    flate2::Compression::new(3),
                ))),
                Some(Compression::Gzip) => InnerEncoder::Gzip(BufWriter::new(GzEncoder::new(
                    writer,
                    flate2::Compression::new(3),
                ))),
                Some(Compression::Snappy) => InnerEncoder::Snappy(FrameEncoder::new(writer)),
                None => InnerEncoder::None(BufWriter::new(writer)),
            },
        }
    }
}

impl<W: Write> Write for TFRecordOutputStream<W> {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        match &mut self.inner {
            InnerEncoder::Zlib(encoder) => encoder.write(buf),
            InnerEncoder::Gzip(encoder) => encoder.write(buf),
            InnerEncoder::Snappy(encoder) => encoder.write(buf),
            InnerEncoder::None(writer) => writer.write(buf),
        }
    }

    fn flush(&mut self) -> Result<()> {
        match &mut self.inner {
            InnerEncoder::Zlib(encoder) => encoder.flush(),
            InnerEncoder::Gzip(encoder) => encoder.flush(),
            InnerEncoder::Snappy(encoder) => encoder.flush(),
            InnerEncoder::None(encoder) => encoder.flush(),
        }
    }
}
