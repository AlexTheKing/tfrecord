const MASK_DELTA: u32 = 0xa282ead8;

pub fn calculate_masked_crc32(data: &[u8]) -> u32 {
    let crc = crc32c::crc32c(data);
    ((crc >> 15) | (crc << 17)).wrapping_add(MASK_DELTA)
}
