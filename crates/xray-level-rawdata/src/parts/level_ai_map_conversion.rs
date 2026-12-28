use std::sync::LazyLock;

use xray_chunk::AiNodePosition;
use xray_editable_level::{EditableAiMapNode, EditableAiMapParams, EditableAiMapTool};
use xray_level::{BuildAimapFile, BuildAimapNode, BuildAimapParams, LevelAiHeader, LevelAiNode};
use xrf_math::{Aabb, EPS_L, Vector3d};

/// Converts `level.ai` to the AI map tool, and the tool to the `build.aimap` the Build hands xrAI
/// (`ESceneAIMapTool::Export`).
///
/// Nodes keep the level's order, cells and links, and the patch size comes from the level. Other settings take a new
/// tool's values, and covers are dropped, since xrAI computes them again. Heights and planes come back as inputs that
/// xrAI packs into the level's values ([`Self::get_tool_height`], [`Self::get_tool_plane`]).
pub(crate) struct LevelAiMapConversion;

impl LevelAiMapConversion {
  /// Decompiles a level's AI map into the tool.
  pub(crate) fn decompile(header: &LevelAiHeader, nodes: impl IntoIterator<Item = LevelAiNode>) -> EditableAiMapTool {
    let params: EditableAiMapParams = EditableAiMapParams {
      patch_size: header.size,
      ..EditableAiMapParams::default()
    };
    let count: u32 = header.count;

    EditableAiMapTool::new(
      header.bounds,
      params,
      nodes
        .into_iter()
        .map(|node: LevelAiNode| {
          let position: Vector3d = header.get_node_position(&node);

          EditableAiMapNode {
            links: node
              .links
              .map(|link| if link < count { link } else { EditableAiMapNode::NO_LINK }),
            plane: Self::get_tool_plane(node.plane),
            position: AiNodePosition {
              x: Self::get_cell(position.x, header.size),
              y: Self::get_tool_height(node.packed_y, header),
              z: Self::get_cell(position.z, header.size),
            },
            flags: 0,
          }
        })
        .collect(),
    )
  }

  /// Exports `tool` as `build.aimap`, repacking each node into the box around every node (`CalculateNodesBBox`,
  /// `PackPosition`).
  pub(crate) fn export(tool: &EditableAiMapTool) -> BuildAimapFile {
    let positions: Vec<Vector3d> = tool.nodes.iter().map(|node| tool.get_node_position(node)).collect();
    let bounds: Aabb = positions.iter().fold(
      Aabb {
        min: Vector3d::new(f32::MAX, f32::MAX, f32::MAX),
        max: Vector3d::new(f32::MIN, f32::MIN, f32::MIN),
      },
      |mut bounds, position| {
        bounds.include_point(position);
        bounds
      },
    );

    BuildAimapFile {
      version: BuildAimapFile::NARROW_LINKS_VERSION,
      bounds,
      params: BuildAimapParams {
        patch_size: tool.params.patch_size,
        test_height: tool.params.test_height,
        can_up: tool.params.can_up,
        can_down: tool.params.can_down,
      },
      nodes: tool
        .nodes
        .iter()
        .zip(&positions)
        .map(|(node, position)| BuildAimapNode {
          links: node.links,
          plane: node.plane,
          position: AiNodePosition {
            y: Self::get_exported_height(node.position.y, &tool.bounds, &bounds),
            ..AiNodePosition::pack(position, tool.params.patch_size, &bounds)
          },
        })
        .collect(),
    }
  }

  /// Returns the tool height that xrAI saves as `level_height`.
  ///
  /// xrAI unpacks an exported height `k` across the export's box and repacks it across the nodes' box, which has the
  /// same floor but is `extent + EPS_L` tall (`CalculateHeight`). It stores
  /// `iFloor(k * extent / (extent + EPS_L) + EPS_L)`, a step below `k` on most nodes.
  ///
  /// The inverse searches a few heights around `level_height * size_y / extent`. Of two that fit it takes the higher,
  /// so the top node comes back at 65535 and the export's box is the level's again. When none fits, as after another
  /// xrAI build's rounding, it keeps the nearest.
  fn get_tool_height(level_height: u16, header: &LevelAiHeader) -> u16 {
    let floor: f32 = header.bounds.min.y;
    let extent: f32 = header.bounds.max.y - floor;

    if level_height == 0 || extent <= 0.0 {
      return 0;
    }

    let estimate: i32 = (f32::from(level_height) * header.size_y / extent).round() as i32;
    let save = |height: u16| {
      AiNodePosition::pack_height(
        AiNodePosition::unpack_height(height, floor, extent),
        floor,
        header.size_y,
      )
    };

    (estimate - 3..=estimate + 3)
      .rev()
      .filter_map(|height| u16::try_from(height).ok())
      .find(|&height| save(height) == level_height)
      .unwrap_or_else(|| estimate.clamp(0, i32::from(u16::MAX)) as u16)
  }

  /// Returns the tool plane that xrAI saves as `level_plane`.
  ///
  /// xrAI decompresses, normalises (`Fplane::build`) and compresses a plane again in single precision, which moves
  /// about one plane in thirty a step. The inverse keeps a plane that saves as itself, else takes the lowest that saves
  /// as the level's. When none does, as after another xrAI build's rounding, it keeps the plane.
  fn get_tool_plane(level_plane: u16) -> u16 {
    static TOOL_PLANES: LazyLock<Vec<u16>> = LazyLock::new(|| {
      let saved: Vec<u16> = (0..=u16::MAX).map(LevelAiMapConversion::save_plane).collect();
      let mut planes: Vec<u16> = (0..=u16::MAX).collect();

      // Descending, so the lowest plane that saves as a level's is written last.
      for plane in (0..=u16::MAX).rev() {
        let level: u16 = saved[usize::from(plane)];

        if saved[usize::from(level)] != level {
          planes[usize::from(level)] = plane;
        }
      }

      planes
    });

    TOOL_PLANES[usize::from(level_plane)]
  }

  /// Returns the plane xrAI saves for an exported `plane` (`xrLoad`, then `xrSaveNodes`).
  pub(crate) fn save_plane(plane: u16) -> u16 {
    Vector3d::from_compressed_normal(plane)
      .normalize()
      .to_compressed_normal()
  }

  /// Repacks a height of the box `from` across the box `to`, as `PackPosition` does but in double precision.
  ///
  /// Single-precision rounding at tens of metres exceeds the `EPS_L` the packing adds, so the editor drops many heights
  /// a step even between equal boxes, and some heights xrAI compiled from could not be exported.
  fn get_exported_height(height: u16, from: &Aabb, to: &Aabb) -> u16 {
    let from_floor: f64 = f64::from(from.min.y);
    let to_floor: f64 = f64::from(to.min.y);
    let to_extent: f64 = f64::from(to.max.y) - to_floor;

    if to_extent <= 0.0 {
      return 0;
    }

    let y: f64 = f64::from(height) / f64::from(u16::MAX) * (f64::from(from.max.y) - from_floor) + from_floor;

    (f64::from(u16::MAX) * (y - to_floor) / to_extent + f64::from(EPS_L))
      .floor()
      .clamp(0.0, f64::from(u16::MAX)) as u16
  }

  /// Returns the cell of a coordinate, in patches from the world origin, rounded to the nearest against float noise.
  fn get_cell(coordinate: f32, patch_size: f32) -> i16 {
    (coordinate / patch_size).round().clamp(-32767.0, 32767.0) as i16
  }
}
