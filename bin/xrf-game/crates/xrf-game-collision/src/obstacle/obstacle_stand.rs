use std::sync::Arc;

use xrf_game_objects::EntityName;
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::{ObstacleMotion, ObstaclePlace, ObstacleShape};
use xrf_visual::VisualTransform;

use crate::creature::creature_shapes::CreatureShapes;
use crate::obstacle::obstacle_entry::ObstacleEntry;
use crate::obstacle::obstacle_form::ObstacleForm;
use crate::shell::shell_cache::ShellCache;

/// Form and place of an online object this step, borrowed from the registry so that an unchanged object allocates
/// nothing.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ObstacleStand<'a> {
  Prop {
    visual: &'a Arc<str>,
    position: Vec3,
    direction: Vec3,
  },
  Creature {
    entity: &'a EntityName,
    position: Vec3,
  },
}

impl ObstacleStand<'_> {
  /// Returns whether the body of `entry` has this form and place.
  pub(crate) fn is_stood_by(&self, entry: &ObstacleEntry) -> bool {
    self.is_form_of(&entry.form) && self.get_position() == entry.position && self.get_direction() == entry.direction
  }

  /// Returns whether `form` is this stand's form.
  pub(crate) fn is_form_of(&self, form: &ObstacleForm) -> bool {
    match (self, form) {
      (Self::Prop { visual, .. }, ObstacleForm::Prop { visual: stood }) => **visual == *stood,
      (Self::Creature { entity, .. }, ObstacleForm::Creature { entity: stood }) => *entity == stood,
      _ => false,
    }
  }

  /// Returns the owned form to keep once the body is made.
  pub(crate) fn to_form(self) -> ObstacleForm {
    match self {
      Self::Prop { visual, .. } => ObstacleForm::Prop {
        visual: Arc::clone(visual),
      },
      Self::Creature { entity, .. } => ObstacleForm::Creature {
        entity: (*entity).clone(),
      },
    }
  }

  /// Returns the position from the object's record.
  pub(crate) fn get_position(&self) -> Vec3 {
    match self {
      Self::Prop { position, .. } | Self::Creature { position, .. } => *position,
    }
  }

  /// Returns the spawn angles of a prop, or zero for a creature, whose upright form has no turn.
  pub(crate) fn get_direction(&self) -> Vec3 {
    match self {
      Self::Prop { direction, .. } => *direction,
      Self::Creature { .. } => Vec3::ZERO,
    }
  }

  /// Returns the motion of the body: static for a prop, kinematic for a creature.
  pub(crate) fn get_motion(&self) -> ObstacleMotion {
    match self {
      Self::Prop { .. } => ObstacleMotion::Static,
      Self::Creature { .. } => ObstacleMotion::Kinematic,
    }
  }

  /// Returns the shape of the body, reading a prop's shell the first time its visual stands.
  ///
  /// Returns `None` for a visual without a shell, which the cache logs once, or a creature without a form.
  pub(crate) fn find_shape(&self, shells: &mut ShellCache, creatures: &CreatureShapes) -> Option<ObstacleShape> {
    match self {
      Self::Prop { visual, .. } => shells.find_or_read(visual).ok().cloned(),
      Self::Creature { entity, .. } => creatures.find(entity).map(|shape| shape.obstacle.clone()),
    }
  }

  /// Returns the place of the body: a prop turned by its spawn angles as its model is drawn, a creature upright.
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
