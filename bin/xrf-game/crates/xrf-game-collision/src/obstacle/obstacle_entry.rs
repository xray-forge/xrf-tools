use xrf_math::glam::Vec3;
use xrf_physics::{ObstacleId, ObstacleShape, StillBody};

use crate::obstacle::obstacle_form::ObstacleForm;
use crate::obstacle::obstacle_stand::ObstacleStand;

/// An object standing as an obstacle: its form, where its record stood it when its body was last placed, and its body
/// in the physics world; `None` for a visual whose shell gives none or a body the world refused, each said once and
/// tried again only once the object's form or place changes.
#[derive(Clone, Debug)]
pub struct ObstacleEntry {
  pub form: ObstacleForm,
  /// The record's position.
  pub position: Vec3,
  /// A prop's spawn angles as its record holds them; zero for a creature.
  pub direction: Vec3,
  pub obstacle: Option<ObstacleId>,
  /// The shape its body has, for what falls against it outside the world it stands in.
  pub(crate) shape: Option<ObstacleShape>,
  /// The sync that last found the object standing, so one no longer standing is swept.
  pub(crate) swept: u64,
}

impl ObstacleEntry {
  /// Returns the body it stands as; `None` for one with none in the world.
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
