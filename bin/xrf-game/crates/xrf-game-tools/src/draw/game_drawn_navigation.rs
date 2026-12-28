use std::sync::Arc;

use xrf_math::glam::{Vec2, Vec3};
use xrf_navigation_mesh::{
  NavigationLinkKind, NavigationMesh, NavigationPolygon, NavigationPolygonId, NavigationReachability,
};
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};

use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_draw_overlays::GameDrawOverlays;

/// Navigation mesh overlays round the player, drawn again as the player walks on.
pub(crate) struct GameDrawnNavigation {
  /// Source mesh, identified by allocation.
  mesh: Arc<NavigationMesh>,
  reachability: NavigationReachability,
  /// Place the overlays are drawn round.
  centre: Vec3,
  pub(crate) overlays: Vec<RenderOverlay>,
}

impl GameDrawnNavigation {
  /// Metres round the player the mesh is drawn within.
  const REACH: f32 = 50.0;

  /// Metres the player moves before the mesh is drawn round the new place.
  const STEP: f32 = 5.0;

  /// Height of what is drawn over the mesh in metres, above what the mesh strays from the ground.
  const LIFT: f32 = 0.2;

  /// Longest line along an edge in metres, so that it follows the ground.
  const PIECE: f32 = 1.4;

  /// Fewest metres between two floors.
  const FLOOR_GAP: f32 = 1.0;

  /// Width of a wall in CSS pixels.
  const WALL_WIDTH: f32 = 3.0;

  /// Width of the other lines in CSS pixels.
  const LINE_WIDTH: f32 = 1.0;

  /// Share of the ground its colour covers.
  const FILL_OPACITY: f32 = 0.3;

  /// Size of the disc at a link's end in CSS pixels.
  const LINK_SIZE: f32 = 8.0;

  /// Draws `mesh` round `centre`.
  pub(crate) fn new(mesh: &Arc<NavigationMesh>, centre: Vec3) -> Self {
    let reachability: NavigationReachability = NavigationReachability::of_main_island(mesh);

    Self {
      mesh: Arc::clone(mesh),
      centre,
      overlays: Self::draw(mesh, &reachability, centre),
      reachability,
    }
  }

  /// Returns whether these overlays show `mesh`.
  pub(crate) fn is_of(&self, mesh: &Arc<NavigationMesh>) -> bool {
    Arc::ptr_eq(&self.mesh, mesh)
  }

  /// Draws the mesh again round `centre` once that lies far enough from the last place.
  pub(crate) fn follow(&mut self, centre: Vec3) {
    if self.centre.distance(centre) >= Self::STEP {
      self.centre = centre;
      self.overlays = Self::draw(&self.mesh, &self.reachability, centre);
    }
  }

  /// Draws `mesh` round `centre`, depth-tested as it is dense, but its few links through what stands in front.
  fn draw(mesh: &NavigationMesh, reachability: &NavigationReachability, centre: Vec3) -> Vec<RenderOverlay> {
    let place: Vec2 = Vec2::new(centre.x, centre.z);
    // The floors' colours, then that of ground nobody gets to.
    let colors: Vec<[f32; 3]> = GameDrawColors::NAVIGATION_FLOORS
      .into_iter()
      .chain([GameDrawColors::NAVIGATION_CLOSED])
      .collect();
    let mut fills: Vec<Vec<[Vec3; 3]>> = vec![Vec::new(); colors.len()];
    let mut walls: Vec<RenderOverlaySegment> = Vec::new();
    let mut openings: Vec<RenderOverlaySegment> = Vec::new();
    let mut links: Vec<RenderOverlaySegment> = Vec::new();
    let mut drops: Vec<Vec3> = Vec::new();
    let mut connections: Vec<Vec3> = Vec::new();

    for id in mesh.find_polygons(place - Vec2::splat(Self::REACH), place + Vec2::splat(Self::REACH)) {
      let polygon: NavigationPolygon<'_> = mesh.get_polygon(id);

      if polygon.get_distance(place) > Self::REACH {
        continue;
      }

      let shade: usize = if reachability.is_reachable(id) {
        Self::count_floors_under(mesh, polygon) % GameDrawColors::NAVIGATION_FLOORS.len()
      } else {
        GameDrawColors::NAVIGATION_FLOORS.len()
      };
      let color: [f32; 3] = colors[shade];

      fills[shade].extend(
        polygon
          .get_height_triangles()
          .map(|triangle| triangle.map(|corner| corner + Vec3::Y * Self::LIFT)),
      );

      for [start, end] in polygon.find_walls() {
        Self::trace(&mut walls, polygon, [start, end], color);
      }

      // Each opening is on both its polygons, and drawn once.
      for portal in polygon.get_portals().iter().filter(|portal| portal.polygon > id) {
        let ends: [Vec3; 2] = [portal.left, portal.right].map(|vertex| mesh.get_vertex(vertex));

        Self::trace(&mut openings, polygon, ends, color);
      }

      for link in polygon.get_links() {
        let (color, ends): ([f32; 3], &mut Vec<Vec3>) = match link.kind {
          NavigationLinkKind::Connection => (GameDrawColors::NAVIGATION_CLOSED, &mut connections),
          NavigationLinkKind::Drop => (GameDrawColors::NAVIGATION_DROP, &mut drops),
        };
        let lift: Vec3 = Vec3::Y * Self::LIFT;

        links.push(GameDrawOverlays::create_segment(
          link.start + lift,
          link.end + lift,
          color,
          color,
        ));
        ends.push(link.end + lift);
      }
    }

    let fills = fills
      .iter()
      .zip(colors)
      .map(|(triangles, color)| GameDrawOverlays::create_triangles(triangles, color, Self::FILL_OPACITY));

    fills
      .chain([
        GameDrawOverlays::create_lines(walls, Self::WALL_WIDTH, true),
        GameDrawOverlays::create_lines(openings, Self::LINE_WIDTH, true),
        GameDrawOverlays::create_lines(links, Self::WALL_WIDTH, false),
        GameDrawOverlays::create_points(drops, GameDrawColors::NAVIGATION_DROP, Self::LINK_SIZE),
        GameDrawOverlays::create_points(connections, GameDrawColors::NAVIGATION_CLOSED, Self::LINK_SIZE),
      ])
      .flatten()
      .collect()
  }

  /// Counts the polygons under the middle of `polygon`.
  fn count_floors_under(mesh: &NavigationMesh, polygon: NavigationPolygon<'_>) -> usize {
    let middle: Vec3 = polygon.get_corners().sum::<Vec3>() / polygon.get_corners().len() as f32;
    let place: Vec2 = Vec2::new(middle.x, middle.z);
    let highest: f32 = polygon.get_height(place) - Self::FLOOR_GAP;

    mesh
      .find_polygons(place, place)
      .map(|id: NavigationPolygonId| mesh.get_polygon(id))
      .filter(|under| under.get_distance(place) == 0.0 && under.get_height(place) < highest)
      .count()
  }

  /// Adds a line between two places on the edge of `polygon`, in pieces that follow its ground.
  fn trace(
    segments: &mut Vec<RenderOverlaySegment>,
    polygon: NavigationPolygon<'_>,
    [start, end]: [Vec3; 2],
    color: [f32; 3],
  ) {
    let count: u32 = (start.distance(end) / Self::PIECE).ceil().max(1.0) as u32;
    let at = |piece: u32| {
      let place: Vec3 = start.lerp(end, piece as f32 / count as f32);

      place.with_y(polygon.get_height(Vec2::new(place.x, place.z)) + Self::LIFT)
    };

    segments.extend((0..count).map(|piece| GameDrawOverlays::create_segment(at(piece), at(piece + 1), color, color)));
  }
}
