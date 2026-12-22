use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::{ObstacleMotion, ObstaclePlace, ObstacleShape};
use xrf_visual::VisualTransform;

use crate::creature::creature_shapes::CreatureShapes;
use crate::obstacle::obstacle_entry::ObstacleEntry;
use crate::obstacle::obstacle_form::ObstacleForm;
use crate::shell::shell_cache::ShellCache;

/// What an online object stands as this step, borrowed from the registry, so an unchanged object costs no allocation:
/// a prop by its visual where its record puts and turns it, or a living creature by its section where it stands.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ObstacleStand<'a> {
  Prop {
    visual: &'a Arc<str>,
    position: Vec3,
    direction: Vec3,
  },
  Creature {
    section: &'a str,
    position: Vec3,
  },
}

impl ObstacleStand<'_> {
  /// Whether `entry`'s body stands as this: the same form, at the same place.
  pub(crate) fn is_stood_by(&self, entry: &ObstacleEntry) -> bool {
    self.is_form_of(&entry.form) && self.get_position() == entry.position && self.get_direction() == entry.direction
  }

  /// Whether `form` is this stand's form.
  pub(crate) fn is_form_of(&self, form: &ObstacleForm) -> bool {
    match (self, form) {
      (Self::Prop { visual, .. }, ObstacleForm::Prop { visual: stood }) => **visual == *stood,
      (Self::Creature { section, .. }, ObstacleForm::Creature { section: stood }) => *section == stood,
      _ => false,
    }
  }

  /// The form this stand keeps once its body is made.
  pub(crate) fn to_form(self) -> ObstacleForm {
    match self {
      Self::Prop { visual, .. } => ObstacleForm::Prop {
        visual: Arc::clone(visual),
      },
      Self::Creature { section, .. } => ObstacleForm::Creature {
        section: String::from(section),
      },
    }
  }

  /// Where the object stands, as its record holds it.
  pub(crate) fn get_position(&self) -> Vec3 {
    match self {
      Self::Prop { position, .. } | Self::Creature { position, .. } => *position,
    }
  }

  /// How a prop's record turns it, its spawn angles; zero for a creature, whose upright form no turn changes.
  pub(crate) fn get_direction(&self) -> Vec3 {
    match self {
      Self::Prop { direction, .. } => *direction,
      Self::Creature { .. } => Vec3::ZERO,
    }
  }

  /// How the body stands: a prop still, a creature moved each step.
  pub(crate) fn get_motion(&self) -> ObstacleMotion {
    match self {
      Self::Prop { .. } => ObstacleMotion::Static,
      Self::Creature { .. } => ObstacleMotion::Kinematic,
    }
  }

  /// The form the body takes: a prop's shell, read the first time its visual stands, or a creature's section's form;
  /// `None` for a visual whose shell gives none, said once by the cache.
  pub(crate) fn find_shape(&self, shells: &mut ShellCache, creatures: &CreatureShapes) -> Option<ObstacleShape> {
    match self {
      Self::Prop { visual, .. } => shells.find_or_read(visual).ok().cloned(),
      Self::Creature { section, .. } => creatures.find(section).map(|shape| shape.obstacle.clone()),
    }
  }

  /// Where the body stands: a prop at its position turned by its spawn angles as the level viewer draws its model, a
  /// creature upright at its position.
  pub(crate) fn find_place(&self) -> ObstaclePlace {
    let rotation: Quat = match self {
      Self::Prop {
        position, direction, ..
      } => {
        let place: Mat4 = Mat4::from_cols_array(
          &VisualTransform::of_spawn(&Vector3d::from(*position), &Vector3d::from(*direction))
            .mirrored()
            .to_matrix(),
        );
        let (_, rotation, _): (Vec3, Quat, Vec3) = place.to_scale_rotation_translation();

        rotation.normalize()
      }
      Self::Creature { .. } => Quat::IDENTITY,
    };

    ObstaclePlace {
      position: self.get_position(),
      rotation,
    }
  }
}
