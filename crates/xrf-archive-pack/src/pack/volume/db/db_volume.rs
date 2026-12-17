use std::io::{BufWriter, Seek, SeekFrom, Write};

use xrf_chunk::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;

use crate::pack::volume::db::{
  ArchiveDescriptorTable, ArchiveVolumeLayout, DbEntry, DbPayloadLocation, DescriptorName,
};
use crate::pack::volume::{ArchiveEncodedEntry, ArchiveSetVolume};

/// One `.db` volume while it is being written: payloads to disk as they come, then the descriptor table.
pub(crate) struct DbVolume {
  file: BufWriter<File>,
  /// Bytes before the first payload.
  opening: u64,
  data_size_position: u64,
  is_headed: bool,
  /// Where the next payload lands, which is what descriptor offsets record.
  position: u64,
  descriptors: ArchiveDescriptorTable,
}

impl DbVolume {
  /// A volume whose opening `layout` measures and `file` already holds, its table starting from `descriptors`.
  pub(super) fn new(file: BufWriter<File>, layout: &ArchiveVolumeLayout, descriptors: ArchiveDescriptorTable) -> Self {
    Self {
      file,
      opening: layout.get_opening_size(),
      data_size_position: layout.get_data_size_position(),
      is_headed: layout.get_header().is_some(),
      position: layout.get_opening_size(),
      descriptors,
    }
  }

  fn narrow_position(position: u64) -> XrfResult<u32> {
    u32::try_from(position).map_err(|_| {
      XrfError::invalid(format!(
        "Volume grew past {} bytes, which an entry offset cannot address",
        u32::MAX
      ))
    })
  }
}

impl ArchiveSetVolume for DbVolume {
  type Entry = DbEntry;
  type Location = DbPayloadLocation;

  fn measure_with(&self, name: &str, entry: Option<&DbEntry>) -> XrfResult<u64> {
    Ok(ArchiveVolumeLayout::get_closed_size(
      self.position + entry.map_or(0, ArchiveEncodedEntry::get_size_compressed),
      self.descriptors.get_size() + DescriptorName::encode(name)?.get_row_size(),
    ))
  }

  /// A stored payload is written from the bytes read, never a copy, which would double the largest entry's memory and
  /// copy the whole archive on the way.
  fn write_entry(&mut self, name: &str, entry: &DbEntry) -> XrfResult<DbPayloadLocation> {
    let payload: &[u8] = entry.get_payload();
    let location: DbPayloadLocation = DbPayloadLocation {
      size_real: entry.get_size_real(),
      size_compressed: u32::narrow(payload.len(), "archive entry payload")?,
      crc: entry.get_crc(),
      offset: Self::narrow_position(self.position)?,
    };

    self.file.write_all(payload)?;
    self.position += payload.len() as u64;
    self.descriptors.push_entry(&DescriptorName::encode(name)?, &location);

    Ok(location)
  }

  fn write_alias(&mut self, name: &str, location: &DbPayloadLocation) -> XrfResult {
    self.descriptors.push_entry(&DescriptorName::encode(name)?, location);

    Ok(())
  }

  fn close(mut self) -> XrfResult<u64> {
    // Everything past the opening is payload, since the descriptor chunk has yet to be written.
    let data_size: u32 = Self::narrow_position(self.position - self.opening)?;

    self.position += if self.is_headed {
      self.descriptors.write_to(&mut self.file)?
    } else {
      self.descriptors.write_plain_to(&mut self.file)?
    };

    // Patch the data chunk's size now that the payloads are behind it.
    self.file.seek(SeekFrom::Start(self.data_size_position))?;
    self.file.write_all(&data_size.to_le_bytes())?;
    self.file.flush()?;

    Ok(self.position)
  }
}
