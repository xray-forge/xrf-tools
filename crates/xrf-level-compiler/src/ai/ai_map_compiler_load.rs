use xray_chunk::AiNodePosition;
use xray_level::{BuildAimapFile, BuildAimapNode, LevelAiGrid};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::ai::ai_map_compiler::AiMapCompiler;
use crate::ai::ai_vertex::AiVertex;

impl AiMapCompiler {
  /// Loads the nodes in `build.aimap`'s order, as xrAI does (`xrLoad`, `xrAI/compiler_load.cpp`).
  ///
  /// Each position is packed and unpacked over the map's box, and each plane normal is decompressed and normalised
  /// again (`Fplane::build`), so both take xrAI's rounding.
  pub(crate) fn load(aimap: &BuildAimapFile) -> XrfResult<Vec<AiVertex>> {
    if aimap.version != BuildAimapFile::NARROW_LINKS_VERSION {
      return Err(XrfError::invalid(format!(
        "Build AI map version {} is not the {} xrAI loads",
        aimap.version,
        BuildAimapFile::NARROW_LINKS_VERSION
      )));
    }

    if aimap.nodes.is_empty() {
      return Err(XrfError::invalid("Build AI map holds no node to compile"));
    }

    let (bounds, size) = (&aimap.bounds, aimap.params.patch_size);
    let grid: LevelAiGrid = LevelAiGrid::new(bounds, size)?;
    let count: usize = aimap.nodes.len();

    aimap
      .nodes
      .iter()
      .enumerate()
      .map(|(index, node): (usize, &BuildAimapNode)| {
        let (x, z) =
          grid.unpack(grid.compress_cell(f32::from(node.position.x) * size, f32::from(node.position.z) * size)?);
        let links: [u32; 4] = node.links.map(|link| link & AiVertex::NO_LINK);

        // Later passes index nodes by link, so a link past the last node is refused here.
        if let Some(link) = links
          .iter()
          .find(|link| **link != AiVertex::NO_LINK && **link as usize >= count)
        {
          return Err(XrfError::invalid(format!(
            "Build AI map node {index} links to node {link}, past the {count} it holds"
          )));
        }

        Ok(AiVertex {
          links,
          normal: Vector3d::from_compressed_normal(node.plane).normalize(),
          position: Vector3d::new(
            x,
            AiNodePosition::unpack_height(node.position.y, bounds.min.y, bounds.max.y - bounds.min.y),
            z,
          ),
          high_cover: [0.0; 4],
          low_cover: [0.0; 4],
        })
      })
      .collect()
  }
}
