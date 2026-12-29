use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_game_objects::PlacementKey;
use xrf_game_volumes::{LevelVolume, VolumeShape};
use xrf_math::glam::{Affine3A, Vec3};
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment};

use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_draw_overlays::GameDrawOverlays;

/// Overlays of a level's volumes round the view, drawn again as the view moves on or somebody enters or leaves one.
pub(crate) struct GameDrawnVolumes {
  /// Source volumes, identified by allocation.
  volumes: Arc<[LevelVolume]>,
  /// Place the overlays are drawn round.
  centre: Vec3,
  /// Placements of the volumes that hold somebody.
  occupied: BTreeSet<PlacementKey>,
  pub(crate) overlays: Vec<RenderOverlay>,
}

impl GameDrawnVolumes {
  /// Metres round the view that a volume is drawn within, from its nearest side.
  const REACH: f32 = 150.0;

  /// Metres the view moves before the volumes are drawn round the new place.
  const STEP: f32 = 10.0;

  /// Width of the lines in CSS pixels.
  const LINE_WIDTH: f32 = 1.0;

  /// Draws `volumes` round `centre`, those of the placements `occupied` as holding somebody.
  pub(crate) fn new(volumes: &Arc<[LevelVolume]>, centre: Vec3, occupied: &BTreeSet<PlacementKey>) -> Self {
    Self {
      volumes: Arc::clone(volumes),
      centre,
      occupied: occupied.clone(),
      overlays: Self::draw(volumes, centre, occupied),
    }
  }

  /// Returns whether these overlays still show `volumes` seen from `centre`, with the same ones `occupied`.
  pub(crate) fn is_of(&self, volumes: &Arc<[LevelVolume]>, centre: Vec3, occupied: &BTreeSet<PlacementKey>) -> bool {
    Arc::ptr_eq(&self.volumes, volumes) && self.centre.distance(centre) < Self::STEP && self.occupied == *occupied
  }

  /// Draws the shapes of `volumes` near `centre`, depth-tested as they are dense.
  fn draw(volumes: &[LevelVolume], centre: Vec3, occupied: &BTreeSet<PlacementKey>) -> Vec<RenderOverlay> {
    let mut segments: Vec<RenderOverlaySegment> = Vec::new();

    for volume in volumes {
      let color: [f32; 3] = if occupied.contains(&volume.placement) {
        GameDrawColors::VOLUME_OCCUPIED
      } else {
        GameDrawColors::VOLUME
      };

      for shape in volume.shapes.iter().filter(|shape| Self::is_near(shape, centre)) {
        segments.extend(Self::create_shape(shape, color));
      }
    }

    GameDrawOverlays::create_lines(segments, Self::LINE_WIDTH, true)
      .into_iter()
      .collect()
  }

  /// Returns whether the upright box around `shape` comes within [`Self::REACH`] of `centre`.
  fn is_near(shape: &VolumeShape, centre: Vec3) -> bool {
    let (low, high): (Vec3, Vec3) = shape.get_bounds();

    centre.clamp(low, high).distance(centre) <= Self::REACH
  }

  /// Creates the edges of a box, or a ball's three rings.
  fn create_shape(shape: &VolumeShape, color: [f32; 3]) -> Vec<RenderOverlaySegment> {
    match shape {
      VolumeShape::Sphere { center, radius } => GameDrawOverlays::create_ball(*center, *radius, color),
      VolumeShape::Box { to_unit, .. } => {
        let from_unit: Affine3A = to_unit.inverse();
        let axes = from_unit.matrix3;

        GameDrawOverlays::create_box(
          Vec3::from(from_unit.translation),
          [axes.x_axis, axes.y_axis, axes.z_axis].map(|side| Vec3::from(side) * 0.5),
          color,
        )
      }
    }
  }
}
