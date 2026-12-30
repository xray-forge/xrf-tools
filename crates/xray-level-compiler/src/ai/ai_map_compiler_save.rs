use uuid::Uuid;
use xray_chunk::AiNodePosition;
use xray_level::{LevelAiFile, LevelAiGrid, LevelAiHeader, LevelAiIdentity, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Aabb, EPS_L};

use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_compilation::AiMapCompilation;
use crate::ai::ai_map_compiler::AiMapCompiler;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::ai::ai_vertex::AiVertex;

impl AiMapCompiler {
  /// Layout xrAI writes, `XRAI_CURRENT_VERSION` of Clear Sky and Call of Pripyat.
  const VERSION: LevelAiVersion = LevelAiVersion::CsCop;

  /// Light stored in every node (`xrAI/compiler_save.cpp`); the 2009 binary stores uninitialised stack bytes instead.
  const LIGHT: u8 = 15;

  /// Widest link of [`Self::VERSION`]; xrAI's `InvalidNode` is stored cut to it.
  const LINK_MASK: u32 = (1 << Self::VERSION.get_link_bits()) - 1;

  /// Saves the nodes as xrAI does (`xrSaveNodes`, `xrAI/compiler_save.cpp`).
  ///
  /// The header's box holds every node, its height grown by `EPS_L` (`CalculateHeight`). Nodes are compressed over that
  /// box, then stably sorted by packed cell with their links renumbered (`CNodeRenumberer`).
  ///
  /// The map keeps the GUID of `identity` while the graph matches, so an existing game spawn still loads the level.
  /// Otherwise its GUID is derived from the graph.
  pub(crate) fn save(
    cell_size: f32,
    vertices: &[AiVertex],
    identity: Option<LevelAiIdentity>,
  ) -> XrfResult<AiMapCompilation> {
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

    // Each link is cut to the layout's width, then renumbered when it names a node.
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
    let graph: Uuid = LevelAiIdentity::derive_graph(&header, nodes.iter().copied());
    let guid: AiMapGuid = match identity {
      Some(identity) if identity.graph == graph => {
        header.guid = identity.guid;

        AiMapGuid::Kept
      }
      _ => {
        header.guid = graph;

        AiMapGuid::Derived
      }
    };

    Ok(AiMapCompilation {
      map: AiMap {
        file: LevelAiFile { header },
        nodes: packed,
      },
      guid,
      traced_on: None,
    })
  }

  /// `compress(c, 15)`: `iFloor(c * 15 + 0.5)` clamped to 0..15.
  fn compress_cover(cover: f32) -> u8 {
    (cover * 15.0 + 0.5).floor().clamp(0.0, 15.0) as u8
  }
}
