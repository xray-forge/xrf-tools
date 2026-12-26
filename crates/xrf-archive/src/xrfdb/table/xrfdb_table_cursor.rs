use std::str::from_utf8;

use xrf_chunk::DeclaredCount;
use xrf_error::{XrfError, XrfResult};

use crate::xrfdb::payload::XrfdbPayloadLocation;

/// Reads an unpacked file list in order, with an error when it ends early.
pub(in crate::xrfdb) struct XrfdbTableCursor<'a> {
  rest: &'a [u8],
}

impl<'a> XrfdbTableCursor<'a> {
  pub(in crate::xrfdb) fn new(table: &'a [u8]) -> Self {
    Self { rest: table }
  }

  pub(in crate::xrfdb) fn is_empty(&self) -> bool {
    self.rest.is_empty()
  }

  /// Reads the block count and the stored size of every block.
  pub(in crate::xrfdb) fn read_block_sizes(&mut self) -> XrfResult<Vec<u32>> {
    let count: u32 = u32::from_le_bytes(self.read_array()?);
    let mut sizes: Vec<u32> = DeclaredCount::new(u64::from(count), "archive blocks")
      .reserve(self.rest.len() as u64, size_of::<u32>() as u64)?;

    for _ in 0..count {
      sizes.push(u32::from_le_bytes(self.read_array()?));
    }

    Ok(sizes)
  }

  /// Reads the payload fields of the next row, which its name follows.
  pub(in crate::xrfdb) fn read_location(&mut self) -> XrfResult<XrfdbPayloadLocation> {
    Ok(XrfdbPayloadLocation {
      code: u8::from_le_bytes(self.read_array()?),
      crc: u32::from_le_bytes(self.read_array()?),
      offset: u64::from_le_bytes(self.read_array()?),
      size_compressed: u64::from_le_bytes(self.read_array()?),
      size_real: u64::from_le_bytes(self.read_array()?),
      first_block: u32::from_le_bytes(self.read_array()?),
    })
  }

  pub(in crate::xrfdb) fn read_name(&mut self) -> XrfResult<&'a str> {
    let size: u16 = u16::from_le_bytes(self.read_array()?);
    let (name, rest): (&[u8], &[u8]) = self
      .rest
      .split_at_checked(usize::from(size))
      .ok_or_else(Self::new_truncated_error)?;

    self.rest = rest;

    from_utf8(name).map_err(|error| XrfError::invalid(format!("archive file list holds a name not in UTF-8: {error}")))
  }

  fn read_array<const N: usize>(&mut self) -> XrfResult<[u8; N]> {
    let (field, rest): (&[u8; N], &[u8]) = self
      .rest
      .split_first_chunk::<N>()
      .ok_or_else(Self::new_truncated_error)?;

    self.rest = rest;

    Ok(*field)
  }

  fn new_truncated_error() -> XrfError {
    XrfError::invalid("archive file list ends inside a row")
  }
}
