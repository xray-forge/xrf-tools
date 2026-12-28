use std::io::Write;
use std::path::Path;

use xray_chunk::{ChunkDataSource, ChunkReader};
use xray_skeleton::SkeletonMotionBank;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, StagedFile, open_file};

/// Motion bank file (`.omf`) that a skinned visual's `motions` reference names, holding the bank's two chunks and
/// nothing else. The engine reads it in `motions_value::load` (`xrCore/Animation/SkeletonMotions.cpp`).
#[derive(Debug)]
pub struct OmfFile {
  pub bank: SkeletonMotionBank,
}

impl OmfFile {
  /// Reads the motion bank file at `path`.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "OMF file was not read")?)
  }

  /// Reads the motion bank from an open file.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads the motion bank from bytes, such as an archive entry's.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads the motion bank from a chunk reader over any data source.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Self::read_from_chunks(&chunks)
  }

  /// Reads the motion bank from its two top-level chunks.
  pub fn read_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Self> {
    XrfError::ensure_equal(chunks.len(), 2, "OMF chunks")?;

    Ok(Self {
      bank: SkeletonMotionBank::read_from_chunks(chunks)
        .map_err(|error| XrfError::invalid(format!("Failed to read OMF motions: {error}")))?,
    })
  }

  /// Writes the file at `path`, creating missing parent directories.
  pub fn write_to_path<P: AsRef<Path>>(&self, path: &P) -> XrfResult {
    let mut bytes: Vec<u8> = Vec::new();

    self.write_to(&mut bytes)?;

    Ok(StagedFile::write_creating_directories(path.as_ref(), &bytes)?)
  }

  /// Writes the file's bytes into `writer`.
  pub fn write_to(&self, writer: &mut dyn Write) -> XrfResult {
    self.bank.write_to(writer)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xray_chunk::ChunkReader;
  use xray_skeleton::{
    SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
  };
  use xrf_error::XrfResult;
  use xrf_fs::StagingFaults;
  use xrf_testing::{FileSlice, GeneratedResources, RefusedPublication};

  use crate::omf_file::OmfFile;

  fn new_mock(version: u16) -> OmfFile {
    let motion = |label: &str, count: u32, keys: Vec<u8>| SkeletonMotion {
      definition: SkeletonMotionDefinition::new_mock(Vec::new()),
      payload: SkeletonMotionPayload {
        label: String::from(label),
        count,
        keys,
      },
    };

    OmfFile {
      bank: SkeletonMotionBank {
        version,
        parts: vec![SkeletonPart {
          name: String::from("default"),
          bones: vec![SkeletonPartBone {
            name: String::from("bip01"),
            run: 0,
          }],
        }],
        motions: vec![
          motion("ak74_draw", 2, vec![1, 9, 8, 7]),
          motion("ak74_idle", 4, vec![0, 1, 2]),
        ],
      },
    }
  }

  #[test]
  fn test_write_read_file() -> XrfResult {
    let filename: String = GeneratedResources::sample_name(file!(), "write_read.omf");
    let original: OmfFile = new_mock(4);

    original.write_to_path(&GeneratedResources::path(&filename))?;

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;
    let chunks: Vec<ChunkReader> = ChunkReader::from_slice(file)?.read_children()?;

    assert_eq!(OmfFile::read_from_chunks(&chunks)?.bank, original.bank);

    Ok(())
  }

  #[test]
  fn keeps_the_previous_file_when_publication_fails() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("omf_file/publication")?.join("motions.omf");

    xrf_fs::write(&path, b"previous")?;
    StagingFaults::fail_next_write();

    assert!(new_mock(4).write_to_path(&path).is_err());
    RefusedPublication::assert_left_previous(&path, b"previous");

    Ok(())
  }

  #[test]
  fn test_read_rejects_unexpected_chunks_count() {
    let chunks: Vec<ChunkReader> = Vec::new();

    assert!(
      OmfFile::read_from_chunks(&chunks).is_err(),
      "Expect read to reject an unexpected OMF chunks count"
    );
  }

  #[test]
  fn test_write_rejects_unsupported_version() {
    let file: OmfFile = new_mock(SkeletonMotionBank::MAXIMUM_VERSION + 1);

    assert!(
      file.write_to(&mut Vec::new()).is_err(),
      "Expect write to reject unsupported omf version"
    );
  }

  #[test]
  fn reads_a_bank_older_than_marks() -> XrfResult {
    // The engine reads every version up to its own with one layout.
    let mut bytes: Vec<u8> = Vec::new();

    new_mock(2).write_to(&mut bytes)?;

    assert_eq!(OmfFile::read_from_bytes(bytes)?.bank, new_mock(2).bank);

    Ok(())
  }

  #[test]
  fn test_write_read_preserves_a_non_text_label() -> XrfResult {
    let filename: String = GeneratedResources::sample_name(file!(), "non_text_label.omf");
    let mut original: OmfFile = new_mock(4);

    // Windows-1251 round-trips every byte, so a scrambled label survives.
    original.bank.motions[0].payload.label = String::from("\u{2019}<\u{0427}\u{2019}\u{201A}m");
    original.bank.motions[0].definition.motion = 50_992;

    original.write_to_path(&GeneratedResources::path(&filename))?;

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;
    let chunks: Vec<ChunkReader> = ChunkReader::from_slice(file)?.read_children()?;

    assert_eq!(OmfFile::read_from_chunks(&chunks)?.bank, original.bank);

    Ok(())
  }
}
