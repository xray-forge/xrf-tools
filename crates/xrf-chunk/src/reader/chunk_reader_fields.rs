use xrf_error::XrfResult;

use crate::bytes::xray_read::XrayRead;
use crate::field::chunk_field_reader::ChunkFieldReader;
use crate::reader::chunk_reader::ChunkReader;
use crate::source::chunk_data_source::ChunkDataSource;

/// Reads the primitives as bytes, as a `NET_Packet` without an ini stream does.
impl<D: ChunkDataSource> ChunkFieldReader for ChunkReader<D> {
  #[inline]
  fn is_field_form(&self) -> bool {
    false
  }

  #[inline]
  fn read_u8(&mut self) -> XrfResult<u8> {
    Ok(XrayRead::read_u8(self)?)
  }

  #[inline]
  fn read_u16(&mut self) -> XrfResult<u16> {
    Ok(XrayRead::read_u16(self)?)
  }

  #[inline]
  fn read_u32(&mut self) -> XrfResult<u32> {
    Ok(XrayRead::read_u32(self)?)
  }

  #[inline]
  fn read_u64(&mut self) -> XrfResult<u64> {
    Ok(XrayRead::read_u64(self)?)
  }

  #[inline]
  fn read_f32(&mut self) -> XrfResult<f32> {
    Ok(XrayRead::read_f32(self)?)
  }

  #[inline]
  fn read_vector3(&mut self) -> XrfResult<[f32; 3]> {
    Ok([
      XrayRead::read_f32(self)?,
      XrayRead::read_f32(self)?,
      XrayRead::read_f32(self)?,
    ])
  }

  #[inline]
  fn read_w1251_string(&mut self) -> XrfResult<String> {
    Self::read_w1251_string(self)
  }

  #[inline]
  fn read_bytes(&mut self, count: usize) -> XrfResult<Vec<u8>> {
    Self::read_bytes(self, count)
  }

  #[inline]
  fn get_position(&self) -> usize {
    usize::try_from(self.read_bytes_len()).expect("bytes read from a chunk fit in memory")
  }

  #[inline]
  fn is_ended(&self) -> bool {
    Self::is_ended(self)
  }

  #[inline]
  fn reserve_declared<V>(&self, count: u64, min_record_size: u64, what: &str) -> XrfResult<Vec<V>> {
    Self::reserve_declared(self, count, min_record_size, what)
  }

  /// Reads the count, checked against the bytes left, then the values in one pass.
  #[inline]
  fn read_u16_vector(&mut self) -> XrfResult<Vec<u16>> {
    Self::read_u16_vector(self)
  }
}
