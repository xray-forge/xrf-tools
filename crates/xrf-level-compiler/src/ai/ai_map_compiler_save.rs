use uuid::Uuid;
use xrf_chunk::ContentGuid;
use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelAiFile, LevelAiGrid, LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_math::{Aabb, AiNodePosition, EPS_L, Vector3d};

use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_compilation::AiMapCompilation;
use crate::ai::ai_map_compiler::AiMapCompiler;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::ai::ai_vertex::AiVertex;

impl AiMapCompiler {
  /// The layout xrAI writes, `XRAI_CURRENT_VERSION` of Clear Sky and Call of Pripyat.
  const VERSION: LevelAiVersion = LevelAiVersion::CsCop;

  /// The light every node is saved with (`xrAI/compiler_save.cpp`); the 2009 binary leaves whatever its stack held.
  const LIGHT: u8 = 15;

  /// A link of [`Self::VERSION`] at full width; xrAI's `InvalidNode` is stored cut to it.
  const LINK_MASK: u32 = (1 << Self::VERSION.get_link_bits()) - 1;

  /// Saves the nodes as xrAI does (`xrSaveNodes`, `xrAI/compiler_save.cpp`): the header's box around every node with
  /// its height grown by `EPS_L` (`CalculateHeight`), each node compressed over it, then the nodes stably sorted by
  /// packed cell with their links renumbered (`CNodeRenumberer`).
  pub(crate) fn save(cell_size: f32, vertices: &[AiVertex], replaced: Option<&AiMap>) -> XrfResult<AiMapCompilation> {
    let bounds: Aabb = Aabb::from_points(vertices.iter().map(|vertex| vertex.position))
      .ok_or_else(|| XrfError::invalid("Level AI-map holds no node to save"))?;
    let size_y: f32 = bounds.max.y - bounds.min.y + EPS_L;
    let grid: LevelAiGrid = LevelAiGrid::new(&bounds, cell_size)?;
    let count: u32 = u32::try_from(vertices.len())
      .map_err(|_| XrfError::invalid("Level AI-map holds more nodes than a header counts"))?;
    let compressed: Vec<LevelAiNode> = vertices
      .iter()
      .map(|vertex| {
        Ok(LevelAiNode {
          links: vertex.links,
          high_cover: vertex.high_cover.map(Self::compress_cover),
          low_cover: vertex.low_cover.map(Self::compress_cover),
          plane: vertex.normal.to_compressed_normal(),
          packed_xz: grid.compress_cell(vertex.position.x, vertex.position.z)?,
          packed_y: AiNodePosition::pack_height(vertex.position.y, bounds.min.y, size_y),
          light: Self::LIGHT,
        })
      })
      .collect::<XrfResult<_>>()?;
    let mut sorted: Vec<usize> = (0..compressed.len()).collect();

    sorted.sort_by_key(|index| compressed[*index].packed_xz);

    let mut renumbering: Vec<u32> = vec![0; sorted.len()];

    for (position, index) in sorted.iter().enumerate() {
      renumbering[*index] = position as u32;
    }

    // Each link is cut to the layout's width as it is compressed, then renumbered when it names a node.
    let nodes: Vec<LevelAiNode> = sorted
      .iter()
      .map(|index| {
        let node: LevelAiNode = compressed[*index];

        LevelAiNode {
          links: node.links.map(|link| {
            let link: u32 = link & Self::LINK_MASK;

            if link < count { renumbering[link as usize] } else { link }
          }),
          ..node
        }
      })
      .collect();
    let mut header: LevelAiHeader = LevelAiHeader {
      version: Self::VERSION as u32,
      count,
      size: cell_size,
      size_y,
      bounds,
      guid: Uuid::nil(),
    };
    let packed: LevelAiNodes = LevelAiNodes::from_nodes(Self::VERSION, &nodes)?;
    let derived: Uuid = Self::derive_guid(&header, nodes.iter().copied());
    let guid: AiMapGuid = match replaced.map(|map| (&map.file.header, &map.nodes)) {
      Some((theirs, nodes)) if Self::derive_guid(theirs, nodes.iter_nodes()) == derived => {
        header.guid = theirs.guid;

        AiMapGuid::Kept
      }
      _ => {
        header.guid = derived;

        AiMapGuid::Derived
      }
    };

    Ok(AiMapCompilation {
      map: AiMap {
        file: LevelAiFile { header },
        nodes: packed,
      },
      guid,
      gpu: None,
    })
  }

  /// `compress(c, 15)`: `iFloor(c * 15 + 0.5)` clamped to 0..15.
  fn compress_cover(cover: f32) -> u8 {
    (cover * 15.0 + 0.5).floor().clamp(0.0, 15.0) as u8
  }

  /// The identity of the graph a game spawn built against the map indexes: how many nodes, of what cell size, and each
  /// one's cell and links in order. Heights, planes, covers and light are no part of it, as no spawn names them, so a
  /// compile that changes only those keeps its identity with or without the map it replaces.
  fn derive_guid(header: &LevelAiHeader, nodes: impl Iterator<Item = LevelAiNode>) -> Uuid {
    let mut guid: ContentGuid = ContentGuid::new();

    guid.update(&header.count.to_le_bytes());
    guid.update(&header.size.to_le_bytes());

    for node in nodes {
      let position: Vector3d = header.get_node_position(&node);

      guid.update(&((position.x / header.size).round() as i32).to_le_bytes());
      guid.update(&((position.z / header.size).round() as i32).to_le_bytes());

      for link in node.links {
        guid.update(&(if link < header.count { link } else { u32::MAX }).to_le_bytes());
      }
    }

    Uuid::from_bytes(guid.finish())
  }
}
