use std::f32::consts::TAU;

use xrf_game_graph::{GameGraph, GameVertexId};
use xrf_math::glam::Vec3;
use xrf_renderer::{EngineSpace, RenderOverlay, RenderOverlaySegment};

use crate::draw::game_draw_colors::GameDrawColors;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

/// The shapes the developer's tools draw into the game's view, built from places in the engine's space into the
/// renderer's overlays, mirrored through `z`. All but the game graph are drawn through what stands in front: each
/// marks something to be found from afar; the graph, dense, is hidden behind the ground as a level's paths are.
pub(crate) struct GameDrawOverlays;

impl GameDrawOverlays {
  /// How tall a smart terrain's post stands, metres.
  pub(crate) const SMART_POST: f32 = 15.0;

  /// How many segments a switch distance's ring is drawn with.
  const SWITCH_RING_SEGMENTS: u16 = 128;

  /// The size of a squad's disc, device pixels.
  const SQUAD_SIZE: f32 = 10.0;

  /// The size of the disc at a smart terrain's post top, device pixels.
  const SMART_SIZE: f32 = 10.0;

  /// The size of an object switching's disc, device pixels.
  const SWITCHED_SIZE: f32 = 5.0;

  /// The size of a graph vertex's disc, device pixels.
  const GRAPH_SIZE: f32 = 5.0;

  /// How tall the actor's post stands over its feet, metres: past the roofs and the trees, so it shows from 100 m.
  pub(crate) const ACTOR_POST: f32 = 30.0;

  /// The radius of the actor's ring on the ground, metres.
  pub(crate) const ACTOR_RING: f32 = 2.0;

  /// How high over the feet the actor's head is marked, metres: a standing eye's height.
  const ACTOR_HEAD: f32 = 1.8;

  /// How many segments the actor's ring is drawn with.
  const ACTOR_RING_SEGMENTS: u16 = 48;

  /// How long the tick over an object nothing draws stands, metres.
  pub(crate) const UNDRAWN_TICK: f32 = 2.0;

  /// The size of the disc at a marker's head, device pixels.
  const HEAD_SIZE: f32 = 18.0;

  /// The size of the disc at a marker's post top, device pixels.
  const TOP_SIZE: f32 = 12.0;

  /// The size of the disc at the place of an object nothing draws, device pixels.
  const UNDRAWN_SIZE: f32 = 16.0;

  /// The actor's marker where its `feet` stand: a post from the feet up, a ring round them on the ground, and a disc at
  /// the head and at the post's top.
  pub(crate) fn mark_actor(feet: Vec3) -> Vec<RenderOverlay> {
    let color: [f32; 3] = GameDrawColors::ACTOR;
    let mut segments: Vec<RenderOverlaySegment> = vec![Self::create_segment(
      feet,
      feet + Vec3::Y * Self::ACTOR_POST,
      color,
      color,
    )];

    segments.extend(Self::create_ring(
      feet,
      Self::ACTOR_RING,
      color,
      Self::ACTOR_RING_SEGMENTS,
    ));

    [
      Self::create_lines(segments, false),
      Self::create_points(vec![feet + Vec3::Y * Self::ACTOR_HEAD], color, Self::HEAD_SIZE),
      Self::create_points(vec![feet + Vec3::Y * Self::ACTOR_POST], color, Self::TOP_SIZE),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// The mark of an inspected object nothing draws, standing at `position`: a disc there and a short tick up from it,
  /// in the selection's colour.
  pub(crate) fn mark_undrawn(position: Vec3) -> Vec<RenderOverlay> {
    let color: [f32; 3] = GameDrawColors::SELECTION;

    [
      Self::create_lines(
        vec![Self::create_segment(
          position,
          position + Vec3::Y * Self::UNDRAWN_TICK,
          color,
          color,
        )],
        false,
      ),
      Self::create_points(vec![position], color, Self::UNDRAWN_SIZE),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// The squads: a disc at each, magenta where a member is online and dim purple where none is, and a line from each
  /// to its smart terrain fading to the smart terrains' blue; drawn through what stands in front.
  pub(crate) fn draw_squads(squads: &[GameDrawSquad]) -> Vec<RenderOverlay> {
    let color = |squad: &GameDrawSquad| {
      if squad.is_online {
        GameDrawColors::SQUAD_ONLINE
      } else {
        GameDrawColors::SQUAD_OFFLINE
      }
    };
    let places = |is_online: bool| -> Vec<Vec3> {
      squads
        .iter()
        .filter(|squad| squad.is_online == is_online)
        .map(|squad| squad.position)
        .collect()
    };
    let segments: Vec<RenderOverlaySegment> = squads
      .iter()
      .filter_map(|squad| {
        let smart: Vec3 = squad.smart?;

        Some(Self::create_segment(
          squad.position,
          smart,
          color(squad),
          GameDrawColors::SMART,
        ))
      })
      .collect();
    let mut overlays: Vec<RenderOverlay> = Self::create_lines(segments, false).into_iter().collect();

    overlays.extend(Self::create_points(
      places(true),
      GameDrawColors::SQUAD_ONLINE,
      Self::SQUAD_SIZE,
    ));
    overlays.extend(Self::create_points(
      places(false),
      GameDrawColors::SQUAD_OFFLINE,
      Self::SQUAD_SIZE,
    ));
    overlays
  }

  /// The smart terrains: a post up from each and a disc at its top, drawn through what stands in front.
  pub(crate) fn draw_smarts(smarts: &[Vec3]) -> Vec<RenderOverlay> {
    let color: [f32; 3] = GameDrawColors::SMART;
    let up: Vec3 = Vec3::Y * Self::SMART_POST;
    let mut overlays: Vec<RenderOverlay> = Self::create_lines(
      smarts
        .iter()
        .map(|smart| Self::create_segment(*smart, *smart + up, color, color))
        .collect(),
      false,
    )
    .into_iter()
    .collect();

    overlays.extend(Self::create_points(
      smarts.iter().map(|smart| *smart + up).collect(),
      color,
      Self::SMART_SIZE,
    ));
    overlays
  }

  /// The switch: a ring at the online distance and one at the offline distance round the actor's record, level at its
  /// height, and a disc at each object switching by them, green online and grey offline; drawn through what stands in
  /// front, so the rings show from a camera flown anywhere.
  pub(crate) fn draw_switch(switch: &GameDrawSwitch) -> Vec<RenderOverlay> {
    let mut segments: Vec<RenderOverlaySegment> = Self::create_ring(
      switch.actor,
      switch.online_distance,
      GameDrawColors::ONLINE,
      Self::SWITCH_RING_SEGMENTS,
    );

    segments.extend(Self::create_ring(
      switch.actor,
      switch.offline_distance,
      GameDrawColors::OFFLINE_RING,
      Self::SWITCH_RING_SEGMENTS,
    ));

    let mut overlays: Vec<RenderOverlay> = Self::create_lines(segments, false).into_iter().collect();

    overlays.extend(Self::create_points(
      switch.online.clone(),
      GameDrawColors::ONLINE,
      Self::SWITCHED_SIZE,
    ));
    overlays.extend(Self::create_points(
      switch.offline.clone(),
      GameDrawColors::OFFLINE,
      Self::SWITCHED_SIZE,
    ));
    overlays
  }

  /// The game graph on graph level `level`: a disc at each of its vertices there and a line along each edge joining
  /// two of them, each edge once; hidden behind what stands in front, as a level's paths are.
  pub(crate) fn draw_graph(graph: &GameGraph, level: u8) -> Vec<RenderOverlay> {
    let color: [f32; 3] = GameDrawColors::GRAPH;
    let on_level = |id: GameVertexId| graph.get_vertex(id).filter(|vertex| vertex.level == level);
    let ids = || {
      (0..graph.len())
        .filter_map(|index| u16::try_from(index).ok())
        .map(GameVertexId)
        .filter_map(|id| Some((id, on_level(id)?)))
    };
    let segments: Vec<RenderOverlaySegment> = ids()
      .flat_map(|(id, vertex)| {
        graph
          .get_edges(id)
          .iter()
          .filter(move |edge| edge.to > id)
          .filter_map(|edge| on_level(edge.to))
          .map(|to| Self::create_segment(vertex.level_point, to.level_point, color, color))
          .collect::<Vec<RenderOverlaySegment>>()
      })
      .collect();
    let mut overlays: Vec<RenderOverlay> = Self::create_lines(segments, true).into_iter().collect();

    overlays.extend(Self::create_points_tested(
      ids().map(|(_, vertex)| vertex.level_point).collect(),
      color,
      Self::GRAPH_SIZE,
      true,
    ));
    overlays
  }

  /// `segments` as one overlay, depth-tested by `is_depth_tested`; none for none.
  fn create_lines(segments: Vec<RenderOverlaySegment>, is_depth_tested: bool) -> Option<RenderOverlay> {
    (!segments.is_empty()).then_some(RenderOverlay::Lines {
      segments,
      is_depth_tested,
    })
  }

  /// A segment from `from` to `to` in the engine's space, coloured `from_color` at its start and `to_color` at its end.
  pub(crate) fn create_segment(from: Vec3, to: Vec3, from_color: [f32; 3], to_color: [f32; 3]) -> RenderOverlaySegment {
    RenderOverlaySegment {
      ends: [EngineSpace::mirror(from).to_array(), EngineSpace::mirror(to).to_array()],
      colors: [from_color, to_color],
    }
  }

  /// A level ring of `radius` round `centre` in the engine's space, of `count` segments in `color`.
  pub(crate) fn create_ring(centre: Vec3, radius: f32, color: [f32; 3], count: u16) -> Vec<RenderOverlaySegment> {
    let at = |index: u16| -> Vec3 {
      let angle: f32 = TAU * f32::from(index) / f32::from(count);

      centre + Vec3::new(angle.cos(), 0.0, angle.sin()) * radius
    };

    (0..count)
      .map(|index| Self::create_segment(at(index), at(index + 1), color, color))
      .collect()
  }

  /// Discs at `positions` in the engine's space, `size` device pixels across, in `color`, drawn through what stands
  /// in front; none for none.
  fn create_points(positions: Vec<Vec3>, color: [f32; 3], size: f32) -> Option<RenderOverlay> {
    Self::create_points_tested(positions, color, size, false)
  }

  /// Discs at `positions` in the engine's space, `size` device pixels across, in `color`, hidden behind what stands in
  /// front by `is_depth_tested`; none for none.
  fn create_points_tested(
    positions: Vec<Vec3>,
    color: [f32; 3],
    size: f32,
    is_depth_tested: bool,
  ) -> Option<RenderOverlay> {
    (!positions.is_empty()).then(|| RenderOverlay::Points {
      positions: positions
        .into_iter()
        .map(|position| EngineSpace::mirror(position).to_array())
        .collect(),
      color,
      size,
      is_depth_tested,
    })
  }
}
