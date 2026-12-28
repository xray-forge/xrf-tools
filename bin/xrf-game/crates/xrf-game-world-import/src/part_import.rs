use xray_spawn::{AlifeObject, AlifeObjectClimable, AlifeObjectInherited, Shape};
use xrf_game_movement::LadderPart;
use xrf_game_objects::PlacementKey;
use xrf_game_state::PlacementParts;
use xrf_math::glam::Vec3;

use crate::volume_import::VolumeImport;

/// Reader of spawn packets into the parts of their placements: which class has which.
pub(crate) struct PartImport;

impl PartImport {
  /// Adds the parts of `object`, placed under `key`, to `parts`. A ladder without a box is logged and gets none.
  pub(crate) fn add_parts(parts: &mut PlacementParts, key: &PlacementKey, object: &AlifeObject) {
    if let Some(volume) = VolumeImport::read_part(&object.inherited) {
      parts.volumes.insert(key.clone(), volume);
    }

    match &object.inherited {
      AlifeObjectInherited::CseAlifeObjectClimable(climable) => match Self::read_ladder(climable) {
        Some(ladder) => {
          parts.ladders.insert(key.clone(), ladder);
        }
        None => log::warn!("Ladder '{}' left out: its climbable has no box", object.header.name),
      },
      AlifeObjectInherited::SeSmartTerrain(_) => {
        parts.smart_terrains.insert(key.clone());
      }
      AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) if lamp.is_spawned_on_r2() => {
        parts.lamps.insert(key.clone());
      }
      _ => {}
    }
  }

  /// Returns the ladder in the first shape of `climable`; `None` when that is no box.
  fn read_ladder(climable: &AlifeObjectClimable) -> Option<LadderPart> {
    match climable.base.shape.first()? {
      // Diagonal of the box matrix, as `CClimableObject::net_Spawn` reads the half sizes.
      Shape::Box(sides) => Some(LadderPart {
        half_size: Vec3::new(sides.x_axis.x, sides.y_axis.y, sides.z_axis.z),
      }),
      Shape::Sphere(_) => None,
    }
  }
}
