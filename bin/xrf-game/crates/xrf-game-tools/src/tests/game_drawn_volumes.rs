//! Volumes of a level drawn round the view: boxes, balls and which hold somebody.

use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_game_objects::PlacementKey;
use xrf_game_volumes::{LevelVolume, VolumePart, VolumePartShape};
use xrf_math::glam::{Mat3, Vec3};
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};

use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_drawn_volumes::GameDrawnVolumes;

fn key(name: &str) -> PlacementKey {
  PlacementKey::new(None, name).expect("a name")
}

fn volume(name: &str, position: Vec3, shape: VolumePartShape) -> LevelVolume {
  LevelVolume::place(key(name), position, Vec3::ZERO, &VolumePart { shapes: vec![shape] }).expect("a volume")
}

/// A camp of 4 by 2 by 6 m, and a ball of 2 m whose nearest side is 148 m away from the origin.
fn volumes() -> Arc<[LevelVolume]> {
  Arc::from([
    volume(
      "camp",
      Vec3::new(10.0, 0.0, 20.0),
      VolumePartShape::Box {
        center: Vec3::Y,
        sides: Mat3::from_diagonal(Vec3::new(4.0, 2.0, 6.0)),
      },
    ),
    volume(
      "mine",
      Vec3::new(-150.0, 0.0, 0.0),
      VolumePartShape::Sphere {
        center: Vec3::ZERO,
        radius: 2.0,
      },
    ),
  ])
}

fn get_segments(drawn: &GameDrawnVolumes) -> &[RenderOverlaySegment] {
  match drawn.overlays.as_slice() {
    [] => &[],
    [
      RenderOverlay::Lines {
        segments,
        is_depth_tested: true,
        ..
      },
    ] => segments,
    overlays => panic!("expected one overlay of tested lines, got {overlays:?}"),
  }
}

#[test]
fn draws_a_box_by_its_edges_and_a_ball_by_its_rings_in_the_colour_of_who_is_inside() {
  let drawn: GameDrawnVolumes = GameDrawnVolumes::new(&volumes(), Vec3::ZERO, &BTreeSet::from([key("camp")]));
  let (camp, mine): (Vec<RenderOverlaySegment>, Vec<RenderOverlaySegment>) = get_segments(&drawn)
    .iter()
    .copied()
    .partition(|segment| segment.colors[0] == GameDrawColors::VOLUME_OCCUPIED);
  let ends = |segments: &[RenderOverlaySegment]| -> Vec<Vec3> {
    segments
      .iter()
      .flat_map(|segment| segment.ends.map(Vec3::from_array))
      .collect()
  };
  let camp_ends: Vec<Vec3> = ends(&camp);

  assert_eq!(camp.len(), 12);
  // The renderer's space mirrors `z`.
  assert_eq!(
    camp_ends.iter().copied().reduce(Vec3::min),
    Some(Vec3::new(8.0, 0.0, -23.0))
  );
  assert_eq!(
    camp_ends.iter().copied().reduce(Vec3::max),
    Some(Vec3::new(12.0, 2.0, -17.0))
  );
  assert_eq!(mine.len(), 72);
  assert!(mine.iter().all(|segment| segment.colors[0] == GameDrawColors::VOLUME));
  assert!(
    ends(&mine)
      .iter()
      .all(|end| (end.distance(Vec3::new(-150.0, 0.0, 0.0)) - 2.0).abs() < 1e-3)
  );
}

#[test]
fn draws_a_turned_box_by_the_corners_of_what_it_holds() {
  let position: Vec3 = Vec3::new(5.0, 1.0, -8.0);
  let part: VolumePart = VolumePart {
    shapes: vec![VolumePartShape::Box {
      center: Vec3::ZERO,
      sides: Mat3::from_diagonal(Vec3::new(4.0, 2.0, 6.0)),
    }],
  };
  let camp: LevelVolume = LevelVolume::place(key("camp"), position, Vec3::new(0.2, 0.7, 0.4), &part).expect("a volume");
  let volumes: Arc<[LevelVolume]> = Arc::from([camp.clone()]);
  let drawn: GameDrawnVolumes = GameDrawnVolumes::new(&volumes, Vec3::ZERO, &BTreeSet::new());
  let corners: Vec<Vec3> = get_segments(&drawn)
    .iter()
    .flat_map(|segment| segment.ends)
    .map(|[x, y, z]| Vec3::new(x, y, -z))
    .collect();
  let half_diagonal: f32 = Vec3::new(2.0, 1.0, 3.0).length();

  assert_eq!(corners.len(), 24);

  for corner in corners {
    assert!((corner.distance(position) - half_diagonal).abs() < 1e-3);
    assert!(camp.contains(position.lerp(corner, 0.999)), "{corner} is outside");
    assert!(!camp.contains(position.lerp(corner, 1.001)), "{corner} is inside");
  }
}

#[test]
fn leaves_out_what_is_far_from_the_view_and_is_kept_until_the_view_or_who_is_inside_changes() {
  let volumes: Arc<[LevelVolume]> = volumes();
  let nobody: BTreeSet<PlacementKey> = BTreeSet::new();
  let drawn: GameDrawnVolumes = GameDrawnVolumes::new(&volumes, Vec3::new(20.0, 0.0, 0.0), &nobody);

  assert_eq!(get_segments(&drawn).len(), 12, "the camp alone");
  assert!(get_segments(&GameDrawnVolumes::new(&volumes, Vec3::X * 1000.0, &nobody)).is_empty());

  assert!(drawn.is_of(&volumes, Vec3::new(25.0, 0.0, 0.0), &nobody));
  assert!(
    !drawn.is_of(&volumes, Vec3::new(40.0, 0.0, 0.0), &nobody),
    "the view moved on"
  );
  assert!(
    !drawn.is_of(&volumes, Vec3::new(20.0, 0.0, 0.0), &BTreeSet::from([key("camp")])),
    "somebody entered"
  );
  assert!(
    !drawn.is_of(&self::volumes(), Vec3::new(20.0, 0.0, 0.0), &nobody),
    "another level"
  );
}
