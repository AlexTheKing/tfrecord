use scroll::{Pread, Pwrite, ctx};

pub struct TFRecordHeader {
    pub length: u64,
    pub length_crc32: u32,
}

impl TFRecordHeader {
    pub fn new(length: u64, length_crc32: u32) -> Self {
        Self {
            length,
            length_crc32,
        }
    }
}

impl<'a> ctx::TryFromCtx<'a, scroll::Endian> for TFRecordHeader {
    type Error = scroll::Error;
    fn try_from_ctx(src: &[u8], endian: scroll::Endian) -> Result<(Self, usize), Self::Error> {
        let mut offset = 0;
        Ok((
            TFRecordHeader {
                length: src.gread_with(&mut offset, endian)?,
                length_crc32: src.gread_with(&mut offset, endian)?,
            },
            offset,
        ))
    }
}

impl ctx::FromCtx<scroll::Endian> for TFRecordHeader {
    fn from_ctx(bytes: &[u8], ctx: scroll::Endian) -> Self {
        ctx::TryFromCtx::try_from_ctx(bytes, ctx).unwrap().0
    }
}

impl ctx::SizeWith<scroll::Endian> for TFRecordHeader {
    fn size_with(_ctx: &scroll::Endian) -> usize {
        std::mem::size_of::<u64>() + std::mem::size_of::<u32>()
    }
}

impl<'a> ctx::TryIntoCtx<scroll::Endian> for TFRecordHeader {
    type Error = scroll::Error;
    fn try_into_ctx(self, dst: &mut [u8], endian: scroll::Endian) -> Result<usize, Self::Error> {
        let mut offset = 0;
        dst.gwrite_with(self.length, &mut offset, endian)?;
        dst.gwrite_with(self.length_crc32, &mut offset, endian)?;
        Ok(offset)
    }
}

pub struct TFRecordFooter {
    pub data_crc32: u32,
}

impl TFRecordFooter {
    pub fn new(data_crc32: u32) -> Self {
        Self { data_crc32 }
    }
}

impl<'a> ctx::TryFromCtx<'a, scroll::Endian> for TFRecordFooter {
    type Error = scroll::Error;
    fn try_from_ctx(src: &[u8], endian: scroll::Endian) -> Result<(Self, usize), Self::Error> {
        let mut offset = 0;
        let data_crc32: u32 = src.gread_with(&mut offset, endian)?;
        Ok((TFRecordFooter { data_crc32 }, offset))
    }
}

impl ctx::FromCtx<scroll::Endian> for TFRecordFooter {
    fn from_ctx(bytes: &[u8], endian: scroll::Endian) -> Self {
        ctx::TryFromCtx::try_from_ctx(bytes, endian).unwrap().0
    }
}

impl ctx::SizeWith<scroll::Endian> for TFRecordFooter {
    fn size_with(_ctx: &scroll::Endian) -> usize {
        std::mem::size_of::<u32>()
    }
}

impl<'a> ctx::TryIntoCtx<scroll::Endian> for TFRecordFooter {
    type Error = scroll::Error;
    fn try_into_ctx(self, dst: &mut [u8], endian: scroll::Endian) -> Result<usize, Self::Error> {
        let mut offset = 0;
        dst.gwrite_with(self.data_crc32, &mut offset, endian)?;
        Ok(offset)
    }
}
