use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::graph::game_vertex_id::GameVertexId;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
  pub game_vertex_id: GameVertexId,
  pub distance: f32,
}

impl GraphEdge {
  pub const MIN_SERIALIZED_SIZE: u64 = 2 + 4;
}

impl ChunkReadWrite for GraphEdge {
  /// Reads the edge from the chunk.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      game_vertex_id: GameVertexId::of_stored(reader.read_u16()?),
      distance: reader.read_f32()?,
    })
  }

  /// Writes the graph edge into the chunk.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u16(self.game_vertex_id.to_stored()?)?;
    writer.write_f32(self.distance)?;

    Ok(())
  }
}

impl LtxImportExport for GraphEdge {
  /// Imports the graph edge from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "Graph section '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      game_vertex_id: GameVertexId::of_stored(section.read_field("game_vertex_id")?),
      distance: section.read_field("distance")?,
    })
  }

  /// Exports the graph edge into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx
      .with_section(section_name)
      .set("game_vertex_id", self.game_vertex_id.to_stored()?)
      .set("distance", self.distance);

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
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::data::graph::game_vertex_id::GameVertexId;
  use crate::data::graph::graph_edge::GraphEdge;

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = String::from("read_write.chunk");
    let mut writer: ChunkWriter = ChunkWriter::new();

    let original: GraphEdge = GraphEdge {
      game_vertex_id: GameVertexId(713),
      distance: 400.50,
    };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 6);

    let bytes_written: usize = writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      0,
    )?;

    assert_eq!(bytes_written, 6);

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;

    assert_eq!(file.bytes_remaining(), 6 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(GraphEdge::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: GraphEdge = GraphEdge {
      game_vertex_id: GameVertexId(352),
      distance: 2554.50,
    };

    let config_path: &Path = &GeneratedResources::sample_path(file!(), "import_export.ltx");
    let mut file: File = GeneratedResources::overwrite(config_path.to_str().expect("Valid path"))?;
    let mut ltx: Ltx = Ltx::new();

    original.export("graph_edge", &mut ltx)?;

    ltx.write_to(&mut file)?;

    assert_eq!(
      GraphEdge::import("graph_edge", &Ltx::read_from_path(config_path)?)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: GraphEdge = GraphEdge {
      game_vertex_id: GameVertexId(713),
      distance: 400.50,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<GraphEdge>(&serialized).map_serialization_err()?
    );

    Ok(())
  }
}
