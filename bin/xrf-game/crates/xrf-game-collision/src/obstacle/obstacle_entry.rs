use xrf_math::glam::Vec3;
use xrf_physics::{ObstacleId, ObstacleShape, StillBody};

use crate::obstacle::obstacle_form::ObstacleForm;
use crate::obstacle::obstacle_stand::ObstacleStand;

/// Object standing as an obstacle, with its form, its last place and its body in the physics world.
///
/// `obstacle` is `None` when the visual gives no shell or the world refused the body. That is logged once and tried
/// again only when the object's form or place changes.
#[derive(Clone, Debug)]
pub struct ObstacleEntry {
  pub form: ObstacleForm,
  /// Position from the object's record.
  pub position: Vec3,
  /// Spawn angles of a prop's record; zero for a creature.
  pub direction: Vec3,
  pub obstacle: Option<ObstacleId>,
  /// Shape of the body, for ragdolls that fall against it outside the world it stands in.
  pub(crate) shape: Option<ObstacleShape>,
  /// Number of the last sync that found the object standing; an older entry is removed.
  pub(crate) swept: u64,
}

impl ObstacleEntry {
  /// Returns the object's body, or `None` when it has none in the world.
  pub(crate) fn find_body(&self) -> Option<StillBody<'_>> {
    let shape: &ObstacleShape = self.shape.as_ref().filter(|_| self.obstacle.is_some())?;
    let stand: ObstacleStand<'_> = match &self.form {
      ObstacleForm::Prop { visual } => ObstacleStand::Prop {
        visual,
        position: self.position,
        direction: self.direction,
      },
      ObstacleForm::Creature { section } => ObstacleStand::Creature {
        section,
        position: self.position,
      },
    };

    Some(StillBody {
      shape,
      place: stand.find_place(),
    })
  }
}
