use xray_level::BuildPrjFile;
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_math::{Aabb, EPS_L, Vector3d};

use crate::geometry::hierarchy::geometry_bounds::GeometryBounds;
use crate::geometry::hierarchy::geometry_hierarchy_points::GeometryHierarchyPoints;
use crate::geometry::hierarchy::geometry_node::GeometryNode;
use crate::geometry::hierarchy::geometry_node_kind::GeometryNodeKind;
use crate::geometry::hierarchy::geometry_sector::GeometrySector;
use crate::geometry::hierarchy::geometry_sector_growth::GeometrySectorGrowth;
use crate::geometry::model::geometry_models::GeometryModels;
use crate::geometry::model::geometry_placement::GeometryPlacement;
use crate::geometry::model::geometry_tree::GeometryTree;
use crate::geometry::visual::geometry_visuals::GeometryVisuals;

/// A level's visual tree and its sectors, as `CBuild::BuildSectors` lays them out (`g_tree`).
///
/// The tree starts with the static visuals in order, then each multi-use reference's trees and its LOD node. A visual
/// is in its material's sector, a tree or LOD in its reference's. Every sector up to the highest must hold a visual.
///
/// Each sector then grows its hierarchy as `CSector::BuildHierrarhy` does. The size limit starts at 8 m and doubles up
/// to twice the scene's widest side. At each limit, every free node takes in the free nodes whose joined box fits,
/// smallest joined volume first and the first of equals. The root is the last node grown, or the sector's only node.
///
/// A portal is listed in both its sectors.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryHierarchy {
  pub nodes: Vec<GeometryNode>,
  pub sectors: Vec<GeometrySector>,
}

/// Node of the tree before its bounds are computed.
struct PlacedNode {
  kind: GeometryNodeKind,
  sector: u16,
}

impl GeometryHierarchy {
  /// Creates the tree of `visuals` and `models`, with `project`'s portals.
  ///
  /// # Errors
  ///
  /// Returns an error for a sector with no visual, or a portal that names a missing sector or the same one on both
  /// sides, which xrLC asserts on.
  pub fn build(visuals: &GeometryVisuals, models: &GeometryModels, project: &BuildPrjFile) -> XrfResult<Self> {
    let leaves: Vec<PlacedNode> = Self::list_leaves(visuals, models);
    let mut points: GeometryHierarchyPoints = Self::gather_points(&leaves, visuals, models);
    let mut nodes: Vec<GeometryNode> = Self::bound(leaves, 0, &points);
    let growths: Vec<(Vec<usize>, GeometrySectorGrowth)> = Self::grow_sectors(&nodes, models);
    let mut grown: Vec<PlacedNode> = Vec::new();
    let mut sectors: Vec<GeometrySector> = Vec::with_capacity(growths.len());

    for (sector, (members, growth)) in growths.iter().enumerate() {
      let first: usize = nodes.len() + grown.len();
      // Index in the tree of a node, from its number within the sector.
      let place = |number: usize| {
        members
          .get(number)
          .copied()
          .unwrap_or_else(|| first + number - members.len())
      };

      for children in growth.get_grown() {
        points.push_over(children.iter().map(|child| place(*child)));
        grown.push(PlacedNode {
          kind: GeometryNodeKind::Hierarchy(children.iter().map(|child| place(*child) as u32).collect()),
          sector: sector as u16,
        });
      }

      sectors.push(GeometrySector {
        root: growth
          .get_root()
          .map(|root| place(root) as u32)
          .ok_or_else(|| XrfError::invalid(format!("Sector {sector} holds no visual")))?,
        portals: Vec::new(),
      });
    }

    nodes.extend(Self::bound(grown, nodes.len(), &points));

    let sector_count: usize = sectors.len();

    for (index, portal) in project.portals.iter().enumerate() {
      let number: u16 = u16::narrow(index, "A portal number")?;

      for side in [portal.sector_front, portal.sector_back] {
        sectors
          .get_mut(usize::from(side))
          .ok_or_else(|| XrfError::invalid(format!("Portal {index} faces sector {side} of {sector_count}")))?
          .portals
          .push(number);
      }
    }

    for (index, sector) in sectors.iter_mut().enumerate() {
      sector.portals.sort_unstable();

      if sector.portals.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(XrfError::invalid(format!(
          "Sector {index} is on both sides of a portal"
        )));
      }
    }

    Ok(Self { nodes, sectors })
  }

  /// Returns the static visuals in order, then each multi-use reference's trees and its LOD.
  fn list_leaves(visuals: &GeometryVisuals, models: &GeometryModels) -> Vec<PlacedNode> {
    let mut leaves: Vec<PlacedNode> = visuals
      .visuals
      .iter()
      .enumerate()
      .map(|(index, visual)| PlacedNode {
        kind: GeometryNodeKind::Visual(index as u32),
        sector: visual.sector,
      })
      .collect();
    let mut lods = models.lods.iter().enumerate().peekable();

    for (index, tree) in models.trees.iter().enumerate() {
      leaves.push(PlacedNode {
        kind: GeometryNodeKind::Tree(index as u32),
        sector: tree.sector,
      });

      let is_last_of_reference: bool = models
        .trees
        .get(index + 1)
        .is_none_or(|next| next.reference != tree.reference);

      if is_last_of_reference && let Some((lod_index, lod)) = lods.next_if(|(_, lod)| lod.reference == tree.reference) {
        leaves.push(PlacedNode {
          kind: GeometryNodeKind::Lod(lod_index as u32),
          sector: lod.sector,
        });
      }
    }

    leaves
  }

  /// Returns the points of `leaves`: a visual's, a tree's as placed, and a LOD's from its trees, which come right
  /// before it.
  fn gather_points(
    leaves: &[PlacedNode],
    visuals: &GeometryVisuals,
    models: &GeometryModels,
  ) -> GeometryHierarchyPoints {
    let own: Vec<Vec<Vector3d>> = leaves
      .par_iter()
      .map(|leaf| match &leaf.kind {
        GeometryNodeKind::Visual(index) => visuals.visuals[*index as usize]
          .vertices
          .iter()
          .map(|vertex| vertex.position)
          .collect(),
        GeometryNodeKind::Tree(index) => {
          let tree: &GeometryTree = &models.trees[*index as usize];

          models.models[tree.model as usize].visuals[tree.visual as usize]
            .vertices
            .iter()
            .map(|vertex| GeometryPlacement::transform(&tree.transform, &vertex.position))
            .collect()
        }
        GeometryNodeKind::Lod(_) | GeometryNodeKind::Hierarchy(_) => Vec::new(),
      })
      .collect();
    let mut points: GeometryHierarchyPoints = GeometryHierarchyPoints::default();

    for (index, (leaf, own)) in leaves.iter().zip(own).enumerate() {
      match &leaf.kind {
        GeometryNodeKind::Lod(lod) => points.push_over(index - models.lods[*lod as usize].trees.len()..index),
        _ => points.push_leaf(own),
      }
    }

    points
  }

  /// Returns the nodes of `placed` with their bounds, reading their points in `points` from node `first` on.
  fn bound(placed: Vec<PlacedNode>, first: usize, points: &GeometryHierarchyPoints) -> Vec<GeometryNode> {
    placed
      .into_par_iter()
      .enumerate()
      .map(|(index, PlacedNode { kind, sector })| GeometryNode {
        kind,
        sector,
        bounds: GeometryBounds::of(points.get(first + index)),
      })
      .collect()
  }

  /// Returns each sector's nodes, by index into `leaves`, and the hierarchy grown over them.
  fn grow_sectors(leaves: &[GeometryNode], models: &GeometryModels) -> Vec<(Vec<usize>, GeometrySectorGrowth)> {
    let sector_count: usize = leaves
      .iter()
      .map(|node| usize::from(node.sector))
      .max()
      .map_or(0, |last| last + 1);
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); sector_count];

    for (index, node) in leaves.iter().enumerate() {
      members[usize::from(node.sector)].push(index);
    }

    // A LOD already holds its trees (`OGF_Node::AddChield`).
    let mut is_under_lod: Vec<bool> = vec![false; models.trees.len()];

    for tree in models.lods.iter().flat_map(|lod| &lod.trees) {
      is_under_lod[*tree as usize] = true;
    }

    let widest: f32 = Self::get_widest_side(leaves);

    members
      .into_par_iter()
      .map(|members| {
        let boxes: Vec<Aabb> = members.iter().map(|index| leaves[*index].bounds.bounds).collect();
        let is_taken: Vec<bool> = members
          .iter()
          .map(|index| matches!(leaves[*index].kind, GeometryNodeKind::Tree(tree) if is_under_lod[tree as usize]))
          .collect();

        (members, GeometrySectorGrowth::grow(boxes, is_taken, widest))
      })
      .collect()
  }

  /// Returns the widest side of the box around `leaves`, grown by `EPS_L`; hierarchy nodes would not widen it.
  fn get_widest_side(leaves: &[GeometryNode]) -> f32 {
    let scene: Aabb = leaves
      .iter()
      .map(|node| node.bounds.bounds)
      .reduce(|first, second| first.merge(&second))
      .unwrap_or(Aabb {
        min: Vector3d::ZERO,
        max: Vector3d::ZERO,
      });
    let side = |min: f32, max: f32| (max + EPS_L) - (min - EPS_L);

    side(scene.min.x, scene.max.x).max(side(scene.min.y, scene.max.y).max(side(scene.min.z, scene.max.z)))
  }
}
