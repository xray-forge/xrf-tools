use xrf_math::glam::Vec2;

use crate::mesh::navigation_link::NavigationLink;
use crate::mesh::navigation_location::NavigationLocation;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::path::leg_goal::LegGoal;
use crate::path::leg_node::LegNode;
use crate::path::leg_opening::LegOpening;
use crate::path::leg_space::LegSpace;
use crate::path::leg_step::LegStep;
use crate::path::navigation_filter::NavigationFilter;
use crate::path::navigation_leg::NavigationLeg;
use crate::path::navigation_turn::NavigationTurn;
use crate::path::route_space::RouteSpace;
use crate::path::string_puller::StringPuller;
use crate::search::a_star::AStar;

/// Finds paths over a mesh a leg at a time (HPA*): a route over its clusters, searched anew for each leg, then the leg
/// through the polygons of its next few clusters, pulled tight.
///
/// The cost follows the distance walked, not the size of the level. A search always runs to its end.
#[derive(Debug)]
pub struct NavigationPathSearch<'a> {
  mesh: &'a NavigationMesh,
  routes: AStar<u32>,
  legs: AStar<LegNode>,
}

impl<'a> NavigationPathSearch<'a> {
  /// Clusters a leg leads ahead on a longer route, some 60 m of a shipped map.
  const LEG_CLUSTERS: usize = 3;

  /// Creates a search over `mesh`.
  pub fn new(mesh: &'a NavigationMesh) -> Self {
    Self {
      mesh,
      routes: AStar::default(),
      legs: AStar::default(),
    }
  }

  /// Returns the number of portals and clusters expanded so far.
  pub fn get_expanded(&self) -> usize {
    self.routes.get_expanded() + self.legs.get_expanded()
  }

  /// Returns the next leg of the way from `from` to `goal` for a creature walking by `filter`, or `None` when no way
  /// leads there.
  ///
  /// # Panics
  ///
  /// Panics when an end is of another mesh and past the last polygon of this one.
  pub fn find_leg(
    &mut self,
    from: NavigationLocation,
    goal: NavigationLocation,
    filter: NavigationFilter<'_>,
  ) -> Option<NavigationLeg> {
    if !self.mesh.is_reachable(from.polygon, goal.polygon) {
      return None;
    }

    let [start, end]: [u32; 2] = [from, goal].map(|place| self.mesh.clusters.get_cluster_of(place.polygon));
    let mut route: Vec<u32> = self
      .routes
      .find(&mut RouteSpace::new(&self.mesh.clusters, start, end))?;
    let is_last: bool = route.len() <= Self::LEG_CLUSTERS + 1;

    route.truncate(Self::LEG_CLUSTERS + 1);

    let target: LegGoal = if is_last {
      LegGoal::Place(goal)
    } else {
      LegGoal::Cluster(*route.last()?)
    };
    let corridor: Vec<u32> = self.widen(&route);
    let mut space: LegSpace<'_> = LegSpace::new(self.mesh, filter, &corridor, from, target);
    let nodes: Vec<LegNode> = self.legs.find(&mut space)?;

    Some(NavigationLeg {
      turns: self.pull(&space, &nodes),
      is_last,
    })
  }

  /// Returns the clusters of `route` and those they lead to, sorted, so that a leg may cut a corner of the route.
  fn widen(&self, route: &[u32]) -> Vec<u32> {
    let mut corridor: Vec<u32> = route
      .iter()
      .flat_map(|cluster| self.mesh.clusters.get_ways(*cluster).iter().chain([cluster]))
      .copied()
      .collect();

    corridor.sort_unstable();
    corridor.dedup();
    corridor
  }

  /// Returns the turns of the way through `nodes`, pulled tight between its drops. The last node is the end of the leg,
  /// and a turn unless the leg ends at the goal.
  fn pull(&self, space: &LegSpace<'_>, nodes: &[LegNode]) -> Vec<NavigationTurn> {
    let mut turns: Vec<NavigationTurn> = Vec::new();
    let mut openings: Vec<LegOpening> = Vec::new();
    let mut start: LegNode = nodes.first().copied().unwrap_or_default();

    for (place, node) in nodes.iter().enumerate() {
      let is_last: bool = place + 1 == nodes.len();

      match node.step {
        LegStep::Start => {}
        LegStep::Goal => {
          openings.push(LegOpening::at(node.place, node.polygon));
          self.pull_stretch(start.place, &openings, &mut turns);
        }
        LegStep::Portal(_) if is_last => {
          let end: LegOpening = LegOpening::at(node.place, node.polygon);

          openings.push(end);
          self.pull_stretch(start.place, &openings, &mut turns);
          turns.push(self.turn_at(end));
        }
        LegStep::Portal(index) => openings.push(space.get_opening(index)),
        LegStep::Drop(index) => {
          let drop: &NavigationLink = &self.mesh.links[index as usize];
          // A drop leads from the middle of a cell to that of the next, and the ledge lies between.
          let place: Vec2 = LegSpace::flatten(drop.start.midpoint(drop.end));
          let ledge: LegOpening =
            LegOpening::at(place, openings.last().map_or(start.polygon, |opening| opening.polygon));
          let landing: NavigationLocation = self.mesh.locate_on(node.polygon, place);

          openings.push(ledge);
          self.pull_stretch(start.place, &openings, &mut turns);
          turns.push(NavigationTurn {
            landing: Some(landing),
            ..self.turn_at(ledge)
          });
          openings.clear();
          start = LegNode {
            place: LegSpace::flatten(landing.position),
            ..*node
          };
        }
      }
    }

    turns
  }

  /// Adds the turns of the string from `start` through `openings`, short of its end.
  fn pull_stretch(&self, start: Vec2, openings: &[LegOpening], turns: &mut Vec<NavigationTurn>) {
    turns.extend(
      StringPuller::pull(start, openings)
        .into_iter()
        .map(|opening| self.turn_at(opening)),
    );
  }

  /// Returns the turn at the single place of `opening`.
  fn turn_at(&self, opening: LegOpening) -> NavigationTurn {
    NavigationTurn {
      location: self.mesh.locate_on(opening.polygon, opening.left),
      landing: None,
    }
  }
}
