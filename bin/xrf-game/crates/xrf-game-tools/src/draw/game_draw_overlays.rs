use std::f32::consts::TAU;

use xrf_collections::BTreeMap;
use xrf_game_graph::{GraphVertexId, LevelId, WorldGraph};
use xrf_game_movement::MovementLadder;
use xrf_game_server::{GameCreatureFall, GameCreatureFallState, GameCreaturePath, GameCreaturePathState};
use xrf_game_state::{GameProjectile, GameProjectileStage};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};
use xrf_visual::EngineSpace;

use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_drawn_path_color::GameDrawnPathColor;
use crate::read::draw::game_draw_body::GameDrawBody;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

/// Builder of the tools' shapes as renderer overlays, from engine-space positions mirrored through `z`.
///
/// Shapes draw through occluders, so they can be found from afar. The dense ones are depth-tested: the game graph, the
/// volumes and the navigation mesh.
pub(crate) struct GameDrawOverlays;

impl GameDrawOverlays {
  /// Smart terrain post height in metres.
  pub(crate) const SMART_POST: f32 = 15.0;

  /// Switch distance ring segments.
  const SWITCH_RING_SEGMENTS: u16 = 128;

  /// Squad disc size in CSS pixels.
  const SQUAD_SIZE: f32 = 10.0;

  /// Smart terrain post-top disc size in CSS pixels.
  const SMART_SIZE: f32 = 10.0;

  /// Switching object disc size in CSS pixels.
  const SWITCHED_SIZE: f32 = 5.0;

  /// Graph vertex disc size in CSS pixels.
  const GRAPH_SIZE: f32 = 5.0;

  /// Length of the line out of a ladder's climbing side past its front, in metres.
  const LADDER_FRONT_LENGTH: f32 = 1.0;

  /// Ladder climbing point disc size in CSS pixels.
  const LADDER_POINT_SIZE: f32 = 8.0;

  /// Height of drawn paths above the ground, in metres.
  const PATH_LIFT: f32 = 0.1;

  /// Segments of the ring around a walking body.
  const PATH_RING_SEGMENTS: u16 = 16;

  /// Segments of each ring of a ball.
  const BALL_RING_SEGMENTS: u16 = 24;

  /// Projectile and falling item disc size in CSS pixels.
  const MOVING_SIZE: f32 = 8.0;

  /// Seconds that the line ahead of a projectile or a falling item shows, as long as the drawing keeps one read.
  const MOVING_AHEAD: f32 = 0.25;

  /// Path goal disc size in CSS pixels.
  const PATH_GOAL_SIZE: f32 = 8.0;

  /// Actor post height above the feet in metres, visible over roofs and trees from 100 m.
  pub(crate) const ACTOR_POST: f32 = 30.0;

  /// Actor ground ring radius in metres.
  pub(crate) const ACTOR_RING: f32 = 2.0;

  /// Actor head mark height above the feet in metres, at a standing eye height.
  const ACTOR_HEAD: f32 = 1.8;

  /// Actor ring segments.
  const ACTOR_RING_SEGMENTS: u16 = 48;

  /// Undrawn object tick length in metres.
  pub(crate) const UNDRAWN_TICK: f32 = 2.0;

  /// Width of the tools' lines in CSS pixels.
  const LINE_WIDTH: f32 = 2.0;

  /// Width of the game graph's edges in CSS pixels, thinner because the graph is dense.
  const GRAPH_LINE_WIDTH: f32 = 1.0;

  /// Marker head disc size in CSS pixels.
  const HEAD_SIZE: f32 = 18.0;

  /// Marker post-top disc size in CSS pixels.
  const TOP_SIZE: f32 = 12.0;

  /// Undrawn object disc size in CSS pixels.
  const UNDRAWN_SIZE: f32 = 16.0;

  /// Creates the actor marker at `feet`: a post, a ground ring, and discs at the head and post top.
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
      Self::create_lines(segments, Self::LINE_WIDTH, false),
      Self::create_points(vec![feet + Vec3::Y * Self::ACTOR_HEAD], color, Self::HEAD_SIZE),
      Self::create_points(vec![feet + Vec3::Y * Self::ACTOR_POST], color, Self::TOP_SIZE),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// Creates the mark of an undrawn inspected object at `position`: a disc and a short upward tick.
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
        Self::LINE_WIDTH,
        false,
      ),
      Self::create_points(vec![position], color, Self::UNDRAWN_SIZE),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// Draws squads as discs, with lines fading to blue at their smart terrains.
  ///
  /// A disc is magenta with an online member, else dim purple.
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
    let mut overlays: Vec<RenderOverlay> = Self::create_lines(segments, Self::LINE_WIDTH, false)
      .into_iter()
      .collect();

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

  /// Draws smart terrains as posts with discs on top.
  pub(crate) fn draw_smarts(smarts: &[Vec3]) -> Vec<RenderOverlay> {
    let color: [f32; 3] = GameDrawColors::SMART;
    let up: Vec3 = Vec3::Y * Self::SMART_POST;
    let mut overlays: Vec<RenderOverlay> = Self::create_lines(
      smarts
        .iter()
        .map(|smart| Self::create_segment(*smart, *smart + up, color, color))
        .collect(),
      Self::LINE_WIDTH,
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

  /// Draws the online and offline distance rings at the height of the actor's record, with discs at the switching
  /// objects, green online and grey offline.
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

    let mut overlays: Vec<RenderOverlay> = Self::create_lines(segments, Self::LINE_WIDTH, false)
      .into_iter()
      .collect();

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

  /// Draws ladders: the edges of each box, a line out of its climbing side, and its lower and upper climbing points.
  pub(crate) fn draw_ladders(ladders: &[MovementLadder]) -> Vec<RenderOverlay> {
    let (color, front): ([f32; 3], [f32; 3]) = (GameDrawColors::LADDER, GameDrawColors::LADDER_FRONT);
    let segments: Vec<RenderOverlaySegment> = ladders
      .iter()
      .flat_map(|ladder| {
        let mut edges: Vec<RenderOverlaySegment> =
          Self::create_box(ladder.center, [ladder.axis, ladder.side, ladder.normal], color);
        let out: Vec3 = ladder.normal + ladder.normal.normalize_or_zero() * Self::LADDER_FRONT_LENGTH;

        edges.push(Self::create_segment(ladder.center, ladder.center + out, front, front));
        edges
      })
      .collect();
    let mut overlays: Vec<RenderOverlay> = Self::create_lines(segments, Self::LINE_WIDTH, false)
      .into_iter()
      .collect();

    overlays.extend(Self::create_points(
      ladders
        .iter()
        .flat_map(|ladder| [ladder.get_lower_point(), ladder.get_upper_point()])
        .collect(),
      front,
      Self::LADDER_POINT_SIZE,
    ));
    overlays
  }

  /// Draws creatures' paths: a line through the turns to a disc at the goal, a ring around the body, and a line to the
  /// creature it gives way to.
  ///
  /// A creature that arrived is drawn as its ring alone.
  pub(crate) fn draw_paths(paths: &[GameCreaturePath]) -> Vec<RenderOverlay> {
    let lift: Vec3 = Vec3::Y * Self::PATH_LIFT;
    let mut segments: Vec<RenderOverlaySegment> = Vec::new();
    let mut goals: BTreeMap<GameDrawnPathColor, Vec<Vec3>> = BTreeMap::new();

    for path in paths {
      let of: GameDrawnPathColor = GameDrawnPathColor::of(path);
      let color: [f32; 3] = of.get_color();
      let feet: Vec3 = Vec3::from_array(path.position_m) + lift;

      segments.extend(Self::create_ring(feet, path.radius_m, color, Self::PATH_RING_SEGMENTS));

      if let Some(asker) = path
        .gives_way_to
        .and_then(|asker| paths.iter().find(|other| other.id.get_raw() == asker))
      {
        segments.push(Self::create_segment(
          feet,
          Vec3::from_array(asker.position_m) + lift,
          color,
          GameDrawnPathColor::of(asker).get_color(),
        ));
      }

      if path.state == GameCreaturePathState::Arrived {
        continue;
      }

      segments.extend(
        path
          .way
          .windows(2)
          .map(|ends| Self::create_segment(ends[0] + lift, ends[1] + lift, color, color)),
      );
      goals.entry(of).or_default().push(Vec3::from_array(path.goal_m) + lift);
    }

    Self::create_lines(segments, Self::LINE_WIDTH, false)
      .into_iter()
      .chain(
        goals
          .into_iter()
          .filter_map(|(of, places)| Self::create_points(places, of.get_color(), Self::PATH_GOAL_SIZE)),
      )
      .collect()
  }

  /// Draws creatures off their feet: a line for each joint of a body, and a disc at the feet of one that staggers or is
  /// worn down by hits.
  pub(crate) fn draw_falls(falls: &[GameCreatureFall]) -> Vec<RenderOverlay> {
    let mut segments: Vec<RenderOverlaySegment> = Vec::new();
    let mut staggering: Vec<Vec3> = Vec::new();
    let mut worn: Vec<Vec3> = Vec::new();

    for fall in falls {
      let color: [f32; 3] = match fall.state {
        GameCreatureFallState::Falling => GameDrawColors::FALL,
        GameCreatureFallState::Lying | GameCreatureFallState::Pinned => GameDrawColors::FALL_LYING,
        GameCreatureFallState::Rising => GameDrawColors::FALL_RISING,
        GameCreatureFallState::Dead => GameDrawColors::FALL_DEAD,
        GameCreatureFallState::Staggering => {
          staggering.push(Vec3::from_array(fall.position_m) + Vec3::Y * Self::PATH_LIFT);

          continue;
        }
        GameCreatureFallState::Worn => {
          worn.push(Vec3::from_array(fall.position_m) + Vec3::Y * Self::PATH_LIFT);

          continue;
        }
      };

      segments.extend(
        fall
          .joints
          .iter()
          .map(|[from, to]| Self::create_segment(*from, *to, color, color)),
      );
    }

    Self::create_lines(segments, Self::LINE_WIDTH, false)
      .into_iter()
      .chain(Self::create_points(
        staggering,
        GameDrawColors::STAGGER,
        Self::PATH_GOAL_SIZE,
      ))
      .chain(Self::create_points(
        worn,
        GameDrawColors::STAGGER_WORN,
        Self::PATH_GOAL_SIZE,
      ))
      .collect()
  }

  /// Draws loose items that fall: a disc at each, and a line of where its speed takes it before the next read.
  pub(crate) fn draw_bodies(bodies: &[GameDrawBody]) -> Vec<RenderOverlay> {
    let color: [f32; 3] = GameDrawColors::FALL;
    let segments: Vec<RenderOverlaySegment> = bodies
      .iter()
      .map(|GameDrawBody { position, velocity }| {
        Self::create_segment(*position, *position + *velocity * Self::MOVING_AHEAD, color, color)
      })
      .collect();
    let positions: Vec<Vec3> = bodies.iter().map(|body| body.position).collect();

    Self::create_lines(segments, Self::LINE_WIDTH, false)
      .into_iter()
      .chain(Self::create_points(positions, color, Self::MOVING_SIZE))
      .collect()
  }

  /// Draws projectiles: a disc at each, and a line of where its speed takes it before the next read.
  pub(crate) fn draw_projectiles(projectiles: &[GameProjectile]) -> Vec<RenderOverlay> {
    let get_color = |stage: GameProjectileStage| match stage {
      GameProjectileStage::Burning => GameDrawColors::PROJECTILE_BURNING,
      GameProjectileStage::Flying => GameDrawColors::PROJECTILE_FLYING,
      GameProjectileStage::Resting => GameDrawColors::PROJECTILE_RESTING,
    };
    let segments: Vec<RenderOverlaySegment> = projectiles
      .iter()
      .filter(|projectile| projectile.stage != GameProjectileStage::Resting)
      .map(|projectile| {
        let color: [f32; 3] = get_color(projectile.stage);
        let ahead: Vec3 = projectile.position + projectile.velocity * Self::MOVING_AHEAD;

        Self::create_segment(projectile.position, ahead, color, color)
      })
      .collect();

    Self::create_lines(segments, Self::LINE_WIDTH, false)
      .into_iter()
      .chain(
        [
          GameProjectileStage::Burning,
          GameProjectileStage::Flying,
          GameProjectileStage::Resting,
        ]
        .into_iter()
        .filter_map(|stage| {
          let positions: Vec<Vec3> = projectiles
            .iter()
            .filter(|projectile| projectile.stage == stage)
            .map(|projectile| projectile.position)
            .collect();

          Self::create_points(positions, get_color(stage), Self::MOVING_SIZE)
        }),
      )
      .collect()
  }

  /// Draws the game graph on graph level `level`: vertex discs, and each edge once, depth-tested.
  pub(crate) fn draw_graph(graph: &WorldGraph, level: LevelId) -> Vec<RenderOverlay> {
    let color: [f32; 3] = GameDrawColors::GRAPH;
    let on_level = |id: GraphVertexId| graph.get_vertex(id).filter(|vertex| vertex.level == level);
    let ids = || graph.iter_vertices().filter(|(_, vertex)| vertex.level == level);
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
    let mut overlays: Vec<RenderOverlay> = Self::create_lines(segments, Self::GRAPH_LINE_WIDTH, true)
      .into_iter()
      .collect();

    overlays.extend(Self::create_points_tested(
      ids().map(|(_, vertex)| vertex.level_point).collect(),
      color,
      Self::GRAPH_SIZE,
      true,
    ));
    overlays
  }

  /// Creates one line overlay from `segments`, `width` CSS pixels wide, or `None` when there are none.
  pub(crate) fn create_lines(
    segments: Vec<RenderOverlaySegment>,
    width: f32,
    is_depth_tested: bool,
  ) -> Option<RenderOverlay> {
    (!segments.is_empty()).then_some(RenderOverlay::Lines {
      segments,
      width,
      is_depth_tested,
    })
  }

  /// Creates engine-space triangles that cover `opacity` of what they lie on, hidden behind the scene, or `None` when
  /// there are none.
  pub(crate) fn create_triangles(triangles: &[[Vec3; 3]], color: [f32; 3], opacity: f32) -> Option<RenderOverlay> {
    (!triangles.is_empty()).then(|| RenderOverlay::Triangles {
      triangles: triangles
        .iter()
        .map(|triangle| triangle.map(|corner| EngineSpace::mirror(corner).to_array()))
        .collect(),
      color,
      opacity,
    })
  }

  /// Creates an engine-space segment from `from` to `to`, coloured `from_color` to `to_color`.
  pub(crate) fn create_segment(from: Vec3, to: Vec3, from_color: [f32; 3], to_color: [f32; 3]) -> RenderOverlaySegment {
    RenderOverlaySegment {
      ends: [EngineSpace::mirror(from).to_array(), EngineSpace::mirror(to).to_array()],
      colors: [from_color, to_color],
    }
  }

  /// Creates the twelve edges of a box around `centre` in `color`, whose `sides` reach from it to the middle of a face.
  pub(crate) fn create_box(centre: Vec3, sides: [Vec3; 3], color: [f32; 3]) -> Vec<RenderOverlaySegment> {
    let signs: [f32; 2] = [-1.0, 1.0];
    let mut edges: Vec<RenderOverlaySegment> = Vec::with_capacity(12);

    for [along, first, second] in [sides, [sides[1], sides[2], sides[0]], [sides[2], sides[0], sides[1]]] {
      for a in signs {
        for b in signs {
          let middle: Vec3 = centre + first * a + second * b;

          edges.push(Self::create_segment(middle - along, middle + along, color, color));
        }
      }
    }

    edges
  }

  /// Creates a ball of `radius` around `centre` in `color`: a ring about each axis.
  pub(crate) fn create_ball(centre: Vec3, radius: f32, color: [f32; 3]) -> Vec<RenderOverlaySegment> {
    [[Vec3::X, Vec3::Z], [Vec3::X, Vec3::Y], [Vec3::Y, Vec3::Z]]
      .into_iter()
      .flat_map(|plane| Self::create_ring_in(plane, centre, radius, color, Self::BALL_RING_SEGMENTS))
      .collect()
  }

  /// Creates a horizontal ring of `radius` around `centre` from `count` segments in `color`.
  pub(crate) fn create_ring(centre: Vec3, radius: f32, color: [f32; 3], count: u16) -> Vec<RenderOverlaySegment> {
    Self::create_ring_in([Vec3::X, Vec3::Z], centre, radius, color, count)
  }

  /// Creates a ring as [`Self::create_ring`] does, in the plane of two axes.
  fn create_ring_in(
    [first, second]: [Vec3; 2],
    centre: Vec3,
    radius: f32,
    color: [f32; 3],
    count: u16,
  ) -> Vec<RenderOverlaySegment> {
    let at = |index: u16| -> Vec3 {
      let angle: f32 = TAU * f32::from(index) / f32::from(count);

      centre + (first * angle.cos() + second * angle.sin()) * radius
    };

    (0..count)
      .map(|index| Self::create_segment(at(index), at(index + 1), color, color))
      .collect()
  }

  /// Creates discs of `size` CSS pixels at `positions`, drawn through occluders, or `None` when there are none.
  pub(crate) fn create_points(positions: Vec<Vec3>, color: [f32; 3], size: f32) -> Option<RenderOverlay> {
    Self::create_points_tested(positions, color, size, false)
  }

  /// Creates discs of `size` CSS pixels at `positions`, or `None` when there are none.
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
