use crate::ai::level_ai_file::LevelAiFile;
use crate::ai::level_ai_node::LevelAiNode;
use crate::ai::level_ai_nodes::LevelAiNodes;

/// Compares two AI maps by their nodes, links and cover.
pub struct LevelAiComparer;

impl LevelAiComparer {
  /// Share of nodes whose cover may differ. SDK 0.7's own `xrAI` differs from the shipped map on 13% of Jupiter's
  /// nodes, where rays graze the edges of faces.
  const COVER_SHARE: f64 = 0.15;

  /// Steps, of 65535, a node's height may differ by from rounding.
  const HEIGHT_STEPS: u16 = 1;

  /// Lowest cosine between two slopes taken as equal. A slope is stored in 126ths, rounded down, so rewriting one can
  /// turn it by up to two degrees.
  const SLOPE_COSINE: f32 = 0.9994;

  /// Describes how the map `nodes` of `file` differs from `reference`, with nothing for differences the game does not
  /// notice. GUIDs are not compared.
  pub fn list_differences(
    (file, nodes): &(LevelAiFile, LevelAiNodes),
    (reference_file, reference): &(LevelAiFile, LevelAiNodes),
  ) -> Vec<String> {
    let (count, reference_count) = (nodes.get_count(), reference.get_count());
    let mut differences: Vec<String> = Vec::new();

    if count != reference_count {
      return vec![format!("it holds {count} nodes, the reference {reference_count}")];
    }

    if file.header.bounds != reference_file.header.bounds
      || (file.header.size, file.header.size_y) != (reference_file.header.size, reference_file.header.size_y)
    {
      differences.push(String::from("its grid covers another box or is of other cells"));
    }

    let is_moved = |node: &LevelAiNode, other: &LevelAiNode| {
      node.packed_xz != other.packed_xz
        || (node.plane != other.plane && node.get_normal().dot(&other.get_normal()) < Self::SLOPE_COSINE)
        || node.packed_y.abs_diff(other.packed_y) > Self::HEIGHT_STEPS
    };
    let is_relinked = |node: &LevelAiNode, other: &LevelAiNode| node.links != other.links;
    let is_covered_otherwise = |node: &LevelAiNode, other: &LevelAiNode| {
      (node.high_cover, node.low_cover) != (other.high_cover, other.low_cover)
    };
    let (mut moved, mut relinked, mut covered) = (0usize, 0usize, 0usize);

    for (node, other) in nodes.iter_nodes().zip(reference.iter_nodes()) {
      moved += usize::from(is_moved(&node, &other));
      relinked += usize::from(is_relinked(&node, &other));
      covered += usize::from(is_covered_otherwise(&node, &other));
    }

    if moved > 0 {
      differences.push(format!("{moved} of {count} nodes stand or slope otherwise"));
    }

    if relinked > 0 {
      differences.push(format!("{relinked} of {count} nodes are linked otherwise"));
    }

    if covered as f64 > count as f64 * Self::COVER_SHARE {
      differences.push(format!("{covered} of {count} nodes have another cover"));
    }

    differences
  }
}
