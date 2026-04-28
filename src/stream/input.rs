use crate::stream::Compression;
use flate2::read::{GzDecoder, ZlibDecoder};
use snap::read::FrameDecoder;
use std::io::{Read, Result};

enum InnerDecoder<R: Read> {
    Zlib(ZlibDecoder<R>),
    Gzip(GzDecoder<R>),
    Snappy(FrameDecoder<R>),
    None(R),
}

pub struct TFRecordInputStream<R: Read> {
    inner: InnerDecoder<R>,
}

impl<R: Read> TFRecordInputStream<R> {
    pub fn new(reader: R, compression: Option<&Compression>) -> Self {
        Self {
            inner: match compression {
                Some(Compression::Zlib) => InnerDecoder::Zlib(ZlibDecoder::new(reader)),
                Some(Compression::Gzip) => InnerDecoder::Gzip(GzDecoder::new(reader)),
                Some(Compression::Snappy) => InnerDecoder::Snappy(FrameDecoder::new(reader)),
                None => InnerDecoder::None(reader),
            },
        }
    }
}

impl<R: Read> Read for TFRecordInputStream<R> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        match &mut self.inner {
            InnerDecoder::Zlib(decoder) => decoder.read(buf),
            InnerDecoder::Gzip(decoder) => decoder.read(buf),
            InnerDecoder::Snappy(decoder) => decoder.read(buf),
            InnerDecoder::None(reader) => reader.read(buf),
        }
    }
}
