use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::navigation_link::NavigationLink;
use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_location::NavigationLocation;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::mesh::polygon_starts::PolygonStarts;
use crate::path::leg_goal::LegGoal;
use crate::path::leg_node::LegNode;
use crate::path::leg_opening::LegOpening;
use crate::path::leg_step::LegStep;
use crate::path::navigation_filter::NavigationFilter;
use crate::path::polygon_crossing::PolygonCrossing;
use crate::search::search_link::SearchLink;
use crate::search::search_space::SearchSpace;

/// Ways through the polygons of a few clusters round a route, searched for the next leg of a path.
///
/// Steps lead from portal to portal, or down a drop. A portal is crossed on the shortest way to the goal through it
/// alone, so a way costs about what it is long once pulled tight. The slot of a portal or a link follows from the place
/// of its cluster in the corridor, so the search is as large as the corridor, not the level.
pub(crate) struct LegSpace<'a> {
  mesh: &'a NavigationMesh,
  filter: NavigationFilter<'a>,
  start: NavigationLocation,
  goal: LegGoal,
  /// Place the goal is measured to.
  target: Vec2,
  /// Clusters the leg stays in, sorted.
  corridor: Vec<LegCluster>,
}

impl<'a> LegSpace<'a> {
  const START_SLOT: usize = 0;
  const GOAL_SLOT: usize = 1;
  /// First slot after those of the ends.
  const FIRST_SLOT: usize = 2;

  /// Creates the space of a leg from `start` to `goal` over the ground of `mesh` in the sorted clusters of `corridor`.
  pub(crate) fn new(
    mesh: &'a NavigationMesh,
    filter: NavigationFilter<'a>,
    corridor: &[u32],
    start: NavigationLocation,
    goal: LegGoal,
  ) -> Self {
    let mut slot: usize = Self::FIRST_SLOT;

    Self {
      mesh,
      filter,
      start,
      target: match goal {
        LegGoal::Place(place) => Self::flatten(place.position),
        LegGoal::Cluster(cluster) => mesh.clusters.get(cluster).centre,
      },
      goal,
      corridor: corridor
        .iter()
        .map(|cluster| {
          let tile: usize = mesh.clusters.get(*cluster).tile as usize;
          let [first, end]: [PolygonStarts; 2] =
            [tile, tile + 1].map(|tile| mesh.polygon_starts[mesh.tile_starts[tile] as usize]);
          let held: LegCluster = LegCluster {
            cluster: *cluster,
            first_portal: first.portal,
            portal_slot: slot,
            first_link: first.link,
            link_slot: slot + (end.portal - first.portal) as usize,
          };

          slot = held.link_slot + (end.link - first.link) as usize;

          held
        })
        .collect(),
    }
  }

  /// Returns `distance` metres as a cost, in millimetres.
  pub(crate) fn to_cost(distance: f32) -> u32 {
    (distance * 1000.0) as u32
  }

  /// Returns the x and z of `position`.
  pub(crate) fn flatten(position: Vec3) -> Vec2 {
    Vec2::new(position.x, position.z)
  }

  /// Returns the opening of portal `index` of the mesh, kept off the walls.
  pub(crate) fn get_opening(&self, index: u32) -> LegOpening {
    let portal: &NavigationPortal = &self.mesh.portals[index as usize];
    let [left, right]: [Vec2; 2] = self.mesh.get_portal_ends(portal);

    LegOpening {
      left,
      right,
      polygon: portal.polygon,
    }
    .narrow(self.mesh.portal_corners.get(index), self.filter.radius)
  }

  /// Returns the metres a walk from `from` over its polygon to `place` counts for, out through `portal` when given.
  fn measure_walk(&self, from: LegNode, place: Vec2, portal: Option<u32>) -> f32 {
    let entry: Option<u32> = match from.step {
      LegStep::Portal(entry) => Some(entry),
      _ => None,
    };
    let crossing: PolygonCrossing = PolygonCrossing {
      polygon: from.polygon,
      from: from.place,
      to: place,
      portals: [entry, portal],
    };

    from.place.distance(place) + self.filter.get_crossing_cost(self.mesh, crossing)
  }

  /// Returns the step to `to`, which has `slot` and costs `metres`.
  fn step(&self, to: LegNode, slot: usize, metres: f32) -> SearchLink<LegNode> {
    SearchLink {
      to,
      slot,
      cost: Self::to_cost(metres),
      estimate: Self::to_cost(to.place.distance(self.target)),
    }
  }

  /// Returns the step from `from` through portal `index`, or `None` back through the one the creature came by.
  fn step_through(&self, from: LegNode, index: u32, slot: usize) -> Option<SearchLink<LegNode>> {
    let portal: &NavigationPortal = &self.mesh.portals[index as usize];
    let ends: [Vec2; 2] = self.mesh.get_portal_ends(portal);

    if let LegStep::Portal(entry) = from.step {
      let [left, right]: [Vec2; 2] = self.mesh.get_portal_ends(&self.mesh.portals[entry as usize]);

      // The same opening from its other side.
      if ends == [right, left] {
        return None;
      }
    }

    let place: Vec2 = self.get_opening(index).find_crossing(from.place, self.target);
    let narrow: f32 = if self.mesh.portal_corners.get(index) == [true, true] {
      self.filter.get_opening_cost(ends[0].distance(ends[1]))
    } else {
      0.0
    };
    let to: LegNode = LegNode {
      step: LegStep::Portal(index),
      place,
      polygon: portal.polygon,
    };

    Some(self.step(to, slot, self.measure_walk(from, place, Some(index)) + narrow))
  }

  /// Returns the step from `from` down link `index`, a drop.
  fn step_down(&self, from: LegNode, index: u32, slot: usize) -> SearchLink<LegNode> {
    let drop: &NavigationLink = &self.mesh.links[index as usize];
    let to: LegNode = LegNode {
      step: LegStep::Drop(index),
      place: Self::flatten(drop.end),
      polygon: drop.polygon,
    };

    self.step(
      to,
      slot,
      self.measure_walk(from, Self::flatten(drop.start), None) + drop.start.distance(drop.end),
    )
  }

  /// Returns the cluster of `polygon`, when the leg stays in it.
  fn find_held(&self, polygon: NavigationPolygonId) -> Option<&LegCluster> {
    let cluster: u32 = self.mesh.clusters.get_cluster_of(polygon);
    let place: usize = self.corridor.partition_point(|held| held.cluster < cluster);

    self.corridor.get(place).filter(|held| held.cluster == cluster)
  }
}

impl SearchSpace for LegSpace<'_> {
  type Node = LegNode;

  fn enter(&mut self) -> SearchLink<LegNode> {
    let place: Vec2 = Self::flatten(self.start.position);

    SearchLink {
      to: LegNode {
        step: LegStep::Start,
        place,
        polygon: self.start.polygon,
      },
      slot: Self::START_SLOT,
      cost: 0,
      estimate: Self::to_cost(place.distance(self.target)),
    }
  }

  fn is_goal(&self, node: LegNode) -> bool {
    match self.goal {
      LegGoal::Place(_) => node.step == LegStep::Goal,
      LegGoal::Cluster(goal) => self.mesh.clusters.get_cluster_of(node.polygon) == goal,
    }
  }

  fn collect_links(&mut self, node: LegNode, links: &mut Vec<SearchLink<LegNode>>) {
    let Some(held) = self.find_held(node.polygon) else {
      return;
    };
    let polygon: usize = node.polygon.get_index();
    let [starts, ends]: [PolygonStarts; 2] = [polygon, polygon + 1].map(|polygon| self.mesh.polygon_starts[polygon]);

    if let LegGoal::Place(goal) = self.goal
      && goal.polygon == node.polygon
    {
      let to: LegNode = LegNode {
        step: LegStep::Goal,
        place: self.target,
        polygon: goal.polygon,
      };

      links.push(self.step(to, Self::GOAL_SLOT, self.measure_walk(node, self.target, None)));
    }

    links.extend(
      (starts.portal..ends.portal)
        .filter(|index| self.find_held(self.mesh.portals[*index as usize].polygon).is_some())
        .filter_map(|index| self.step_through(node, index, held.portal_slot + (index - held.first_portal) as usize)),
    );
    links.extend(
      (starts.link..ends.link)
        .filter(|index| {
          let link: &NavigationLink = &self.mesh.links[*index as usize];

          link.kind == NavigationLinkKind::Drop && self.find_held(link.polygon).is_some()
        })
        .map(|index| self.step_down(node, index, held.link_slot + (index - held.first_link) as usize)),
    );
  }
}

/// Cluster of a leg's corridor, and where the portals and links of its tile have their slots.
struct LegCluster {
  cluster: u32,
  first_portal: u32,
  portal_slot: usize,
  first_link: u32,
  link_slot: usize,
}
