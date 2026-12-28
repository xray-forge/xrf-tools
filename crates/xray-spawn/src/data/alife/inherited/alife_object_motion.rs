use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectMotion {
  pub motion_name: String,
}

impl AlifeObjectMotion {
  /// Returns the name of the motion (`CSE_Motion::get_motion`), `None` when it is empty.
  pub fn get_name(&self) -> Option<&str> {
    Some(self.motion_name.trim()).filter(|name| !name.is_empty())
  }
}

impl ChunkFieldReadWrite for AlifeObjectMotion {
  /// Reads the motion object from the chunk.
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      motion_name: reader.read_w1251_string()?,
    })
  }

  /// Writes the motion object into the chunk.
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_w1251_string(&self.motion_name)?;

    Ok(())
  }
}

impl LtxImportExport for AlifeObjectMotion {
  /// Imports the motion object from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      motion_name: section.read_field("motion_name")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx.with_section(section_name).set("motion_name", &self.motion_name);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn test_get_name_names_none_for_an_empty_motion() {
    let motion = |name: &str| AlifeObjectMotion {
      motion_name: name.to_owned(),
    };

    assert_eq!(
      motion(" camera_effects\\fireball.anm ").get_name(),
      Some("camera_effects\\fireball.anm")
    );
    assert_eq!(motion("  ").get_name(), None);
  }

  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
  use xrf_error::XrfResult;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::data::alife::inherited::alife_object_motion::AlifeObjectMotion;

  #[test]
  fn test_read_write() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    let original: AlifeObjectMotion = AlifeObjectMotion {
      motion_name: String::from("motion-name"),
    };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 12);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 12);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 12 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?.read_child_by_index(0)?;

    assert_eq!(AlifeObjectMotion::read(&mut reader)?, original);

    Ok(())
  }
}
