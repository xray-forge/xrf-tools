use xray_editable_level::{
  EditableFogVolumeObject, EditableGlowObject, EditableLightObject, EditableObjectTransform, EditableParticleObject,
  EditablePortalObject, EditableShapeElement, EditableShapeObject, EditableSoundEnvironmentObject,
  EditableSoundSourceObject, EditableSpawnPointKind, EditableSpawnPointObject, EditableToolObject, EditableWayObject,
};
use xrf_math::Vector3d;
use xrf_renderer_contract::RenderHelperIcon;

use crate::scene::{SceneHelperLook, SceneRenderSpace};

/// Section named by an actor's spawn point, where the game starts the player.
const ACTOR_SECTION: &str = "actor";

/// Typed object without geometry that the editor marks with a helper, as the SDK's editor does.
pub(crate) trait SceneHelpedObject: EditableToolObject {
  /// Returns the object's helper, or `None` for an object that draws none.
  fn get_look(&self) -> Option<SceneHelperLook>;

  /// Returns the helper drawn beside the object's model, without an icon; `None` by default.
  fn get_modelled_look(&self) -> Option<SceneHelperLook> {
    None
  }
}

/// A spawn point draws its attached shape's volume, or an icon chosen by section or type without the game's configs.
///
/// An environment modifier draws the sphere it reaches, as the level viewer does for `level.env_mod`. An entity drawn
/// as its model keeps its volume and loses its icon.
impl SceneHelpedObject for EditableSpawnPointObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    let transform: &EditableObjectTransform = &self.object.transform;

    match &self.kind {
      EditableSpawnPointKind::RespawnPoint { .. } => Some(SceneHelperLook::icon_at(
        SceneRenderSpace::place(transform),
        RenderHelperIcon::RespawnPoint,
      )),
      EditableSpawnPointKind::EnvironmentModifier { radius, .. } => {
        SceneHelperLook::of_sphere(&transform.position, *radius).or_else(|| {
          Some(SceneHelperLook::icon_at(
            SceneRenderSpace::place(transform),
            RenderHelperIcon::SpawnPoint,
          ))
        })
      }
      EditableSpawnPointKind::Entity { section, .. } => self.get_modelled_look().or_else(|| {
        Some(SceneHelperLook::icon_at(
          SceneRenderSpace::place(transform),
          if section == ACTOR_SECTION {
            RenderHelperIcon::ActorStart
          } else {
            RenderHelperIcon::SpawnPoint
          },
        ))
      }),
    }
  }

  /// Returns the entity's attached shape volume, placed as the build passes it to the game object: the spawn point's
  /// position and rotation, with the shape's scale applied to its elements.
  fn get_modelled_look(&self) -> Option<SceneHelperLook> {
    self.attached.as_ref().and_then(|attached| {
      let elements: Vec<EditableShapeElement> = attached.get_scaled_elements();

      SceneHelperLook::of_elements(
        &EditableObjectTransform {
          scale: Vector3d::ONE,
          ..self.object.transform
        },
        &elements,
      )
    })
  }
}

/// A way draws its links as arrows and a mark at each point, as the level viewer draws a patrol path.
impl SceneHelpedObject for EditableWayObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    SceneHelperLook::of_path(&self.points, RenderHelperIcon::PatrolPoint)
  }
}

/// A shape draws its spheres and boxes.
impl SceneHelpedObject for EditableShapeObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    SceneHelperLook::of_elements(&self.object.transform, &self.shape.elements)
  }
}

/// A sound environment draws its shape, whose first box splits the inner environment from the outer.
impl SceneHelpedObject for EditableSoundEnvironmentObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    SceneHelperLook::of_elements(&self.object.transform, &self.shape.elements)
  }
}

/// A fog volume draws the unit box its transform places, which the build exports regardless of the shape's elements.
impl SceneHelpedObject for EditableFogVolumeObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    Some(SceneHelperLook::of_unit_box(&self.object.transform))
  }
}

/// A light draws its icon, as the level viewer draws a static light.
impl SceneHelpedObject for EditableLightObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    Some(SceneHelperLook::icon_at(
      SceneRenderSpace::place(&self.object.transform),
      RenderHelperIcon::Light,
    ))
  }
}

/// A glow draws the sphere of its draw and cull radius, or the light icon without a radius.
impl SceneHelpedObject for EditableGlowObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    SceneHelperLook::of_sphere(&self.object.transform.position, self.radius).or_else(|| {
      Some(SceneHelperLook::icon_at(
        SceneRenderSpace::place(&self.object.transform),
        RenderHelperIcon::Light,
      ))
    })
  }
}

/// A sound source draws its icon at its own position, which its transform does not move.
///
/// Its distances are not drawn: the scene saves them as last read from the sound file, or as defaults in a decompiled
/// scene, and the sound file is not read here.
impl SceneHelpedObject for EditableSoundSourceObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    Some(SceneHelperLook::icon_at(
      SceneRenderSpace::place_at(&self.position),
      RenderHelperIcon::Sound,
    ))
  }
}

/// A particle effect draws its icon, as the level viewer draws a static one.
impl SceneHelpedObject for EditableParticleObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    Some(SceneHelperLook::icon_at(
      SceneRenderSpace::place(&self.object.transform),
      RenderHelperIcon::Particles,
    ))
  }
}

/// A portal draws the outline of its polygon, whose corners are in world space.
impl SceneHelpedObject for EditablePortalObject {
  fn get_look(&self) -> Option<SceneHelperLook> {
    SceneHelperLook::of_outline(&self.vertices)
  }
}
