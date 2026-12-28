use xray_level::{LevelAiFile, LevelAiHeader, LevelAiNode, LevelAiNodes};
use xrf_error::XrfResult;
use xrf_level_source::{LevelSource, SelectedLevel};
use xrf_renderer_contract::{RenderAiMapNode, RenderLevelAiMap};
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

/// Change event name of the AI map part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_AI_MAP_PART: &str = "aiMap";

/// Session part recording the inputs of a level's AI map, `level.ai`; the renderer holds the map.
pub struct LevelAiMapPart;

impl SessionPart for LevelAiMapPart {
  type Value = ();

  const NAME: &'static str = LEVEL_AI_MAP_PART;

  const IS_POOLED: bool = false;
}

impl LevelAiMapPart {
  /// Reads the open level's AI map for the renderer, recording its inputs; `None` when the level has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the map cannot be read.
  pub(crate) fn read(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
  ) -> XrfResult<Option<RenderLevelAiMap>> {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::read_recorded(&current.source, search))
  }

  fn read_recorded(source: &LevelSource, search: &XraySearch) -> XrfResult<Option<RenderLevelAiMap>> {
    let Some(bytes) = source.read_optional_file(search, LevelAiFile::FILE_NAME)? else {
      return Ok(None);
    };
    let (file, nodes) = LevelAiFile::read_with_nodes_from_bytes(bytes)
      .map_err(|error| source.create_read_error(LevelAiFile::FILE_NAME, &error))?;

    Ok(Some(Self::describe(&file.header, &nodes)))
  }

  /// Packs `header` and `nodes` into the renderer's debug-view map.
  fn describe(header: &LevelAiHeader, nodes: &LevelAiNodes) -> RenderLevelAiMap {
    let pack_cover = |cover: [u8; 4]| {
      cover.iter().zip([0, 4, 8, 12]).fold(0u16, |packed, (value, shift)| {
        packed | (u16::from(*value & 0xF) << shift)
      })
    };

    RenderLevelAiMap {
      min_x: header.bounds.min.x,
      min_z: header.bounds.min.z,
      cell_size: header.size,
      row_length: header.get_row_length(),
      column_length: header.get_column_length(),
      floor: header.bounds.min.y,
      height: header.size_y,
      nodes: nodes
        .iter_nodes()
        .map(|node: LevelAiNode| RenderAiMapNode {
          cell: node.packed_xz,
          height: node.packed_y,
          high_cover: pack_cover(node.high_cover),
          low_cover: pack_cover(node.low_cover),
          missing_links: (0..4)
            .filter(|side| node.links[*side] >= header.count)
            .fold(0u8, |missing, side| missing | (1 << side)),
        })
        .collect(),
    }
  }
}
