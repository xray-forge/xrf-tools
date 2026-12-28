use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};
use xrf_math::Vector3d;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtefactSpawnPoint {
  pub position: Vector3d,
  pub level_vertex_id: u32,
  pub distance: f32,
}

impl ArtefactSpawnPoint {
  /// Size of one `CLevelPoint`: the position, the level vertex id and the distance.
  pub const MIN_SERIALIZED_SIZE: u64 = 12 + 4 + 4;
}

impl ChunkReadWrite for ArtefactSpawnPoint {
  /// Reads the artefact spawn point from the chunk.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      position: reader.read_xr()?,
      level_vertex_id: reader.read_u32()?,
      distance: reader.read_f32()?,
    })
  }

  /// Writes the artefact spawn point into the chunk.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_xr(&self.position)?;
    writer.write_u32(self.level_vertex_id)?;
    writer.write_f32(self.distance)?;

    Ok(())
  }
}

impl LtxImportExport for ArtefactSpawnPoint {
  /// Imports the artefact spawn point from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "Artefact spawn point section '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      position: section.read_field("position")?,
      level_vertex_id: section.read_field("level_vertex_id")?,
      distance: section.read_field("distance")?,
    })
  }

  /// Exports the artefact spawn point into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx
      .with_section(section_name)
      .set("distance", self.distance)
      .set("position", self.position)
      .set("level_vertex_id", self.level_vertex_id);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Seek, SeekFrom, Write, read_to_string};
  use std::path::Path;

  use serde_json::to_string_pretty;
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_fs::File;
  use xrf_ltx::{Ltx, LtxImportExport};
  use xrf_math::Vector3d;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::data::artefact_spawn::artefact_spawn_point::ArtefactSpawnPoint;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: ArtefactSpawnPoint = ArtefactSpawnPoint {
      position: Vector3d::new_mock(),
      level_vertex_id: 1000,
      distance: 500.55,
    };

    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 20);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 20);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 20 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(ArtefactSpawnPoint::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: ArtefactSpawnPoint = ArtefactSpawnPoint {
      position: Vector3d::new_mock(),
      level_vertex_id: 1001,
      distance: 6213.123,
    };

    let config_path: &Path = &GeneratedResources::sample_path(file!(), "import_export.ltx");
    let mut file: File = GeneratedResources::overwrite_path(config_path)?;
    let mut ltx: Ltx = Ltx::new();

    original.export("artefact_spawn_point", &mut ltx)?;
    ltx.write_to(&mut file)?;

    assert_eq!(
      ArtefactSpawnPoint::import("artefact_spawn_point", &Ltx::read_from_path(config_path)?)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: ArtefactSpawnPoint = ArtefactSpawnPoint {
      position: Vector3d::new_mock(),
      level_vertex_id: 1001,
      distance: 3452.123,
    };

    let mut file: File =
      GeneratedResources::overwrite_path(GeneratedResources::sample_path(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<ArtefactSpawnPoint>(&serialized).map_serialization_err()?
    );

    Ok(())
  }
}
