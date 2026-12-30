use xrf_error::{XrfError, XrfResult};
use xrf_hash::Crc32;

/// Zip archive of one file, stored as it is.
pub(crate) struct StoredZip;

impl StoredZip {
  const LOCAL_HEADER: u32 = 0x0403_4B50;
  const CENTRAL_HEADER: u32 = 0x0201_4B50;
  const END: u32 = 0x0605_4B50;
  /// Version 2.0, the first with directories in names.
  const VERSION: u16 = 20;
  /// Midnight of 1 January 1980, the earliest there is, so that the same file always makes the same archive.
  const TIME: [u16; 2] = [0, 0x0021];

  /// Writes the archive with the file `name`, whose directories `/` separates.
  ///
  /// # Errors
  ///
  /// Returns an error when the name or the file is longer than the format counts.
  pub(crate) fn render(name: &str, contents: &[u8]) -> XrfResult<Vec<u8>> {
    let entry: Vec<u8> = Self::render_entry(name, contents)?;
    let refuse = |_| XrfError::invalid("The file is too long for a zip archive");
    let mut zip: Vec<u8> = Vec::new();

    zip.extend(Self::LOCAL_HEADER.to_le_bytes());
    zip.extend(&entry);
    zip.extend(name.as_bytes());
    zip.extend(contents);

    let directory: u32 = u32::try_from(zip.len()).map_err(refuse)?;

    zip.extend(Self::CENTRAL_HEADER.to_le_bytes());
    zip.extend(Self::VERSION.to_le_bytes());
    zip.extend(&entry);
    // Comment length, disk, two sets of attributes and the place of the file: all none, or the start.
    zip.extend([0; 14]);
    zip.extend(name.as_bytes());

    let size: u32 = u32::try_from(zip.len()).map_err(refuse)? - directory;

    zip.extend(Self::END.to_le_bytes());
    // Number of this disk, and of the one with the list.
    zip.extend([0; 4]);
    // Files on this disk, and in all.
    zip.extend([1, 0, 1, 0]);
    zip.extend(size.to_le_bytes());
    zip.extend(directory.to_le_bytes());
    // Length of the comment.
    zip.extend([0; 2]);

    Ok(zip)
  }

  /// Writes the part of a header that stands both before the file and in the list at the end.
  fn render_entry(name: &str, contents: &[u8]) -> XrfResult<Vec<u8>> {
    let refuse = |_| XrfError::invalid("The file is too long for a zip archive");
    let size: u32 = u32::try_from(contents.len()).map_err(refuse)?;
    let mut entry: Vec<u8> = Vec::new();

    entry.extend(Self::VERSION.to_le_bytes());
    // No flags, and no compression.
    entry.extend([0; 4]);
    entry.extend(Self::TIME.iter().flat_map(|it| it.to_le_bytes()));
    entry.extend(Crc32::of(contents).to_le_bytes());
    entry.extend(size.to_le_bytes());
    entry.extend(size.to_le_bytes());
    entry.extend(u16::try_from(name.len()).map_err(refuse)?.to_le_bytes());
    // Length of the extra fields.
    entry.extend([0; 2]);

    Ok(entry)
  }
}
