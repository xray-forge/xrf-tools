use serde::Serialize;
use xray_editable_level::{
  EditableFogVolumeObject, EditableGlowObject, EditableLightObject, EditableParticleObject, EditablePortalObject,
  EditableSectorObject, EditableShapeObject, EditableSoundEnvironmentObject, EditableSoundSourceObject,
  EditableSpawnPointObject, EditableWayObject,
};
use xrf_math::{Vector2d, Vector3d};

use crate::scene::{SceneLightType, SceneSectorItem, SceneShape, SceneSpawnKind, SceneWayPoint, SceneWayType};

/// Properties of one kind of scene object, beyond its name and transform; one variant per object tool.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum SceneObjectProperties {
  /// Placed library object, `scene_object.part`.
  SceneObject {
    /// `.object` it places: a path below the objects roots, without its extension.
    reference: String,
    flags: u32,
    /// Whether the `.object` was found in the scene's objects roots.
    is_found: bool,
  },
  /// Meshes the renderer culls together, `sector.part`.
  Sector {
    /// Colour in the editor: red, green, blue and alpha bytes.
    color: [u8; 4],
    /// Whether the sector takes everything no other sector holds.
    is_default: bool,
    /// Level map index the sector switches to; absent when it switches to none.
    map_index: Option<u8>,
    items: Vec<SceneSectorItem>,
  },
  /// Polygon through which one sector is seen from another, `portal.part`.
  Portal {
    sector_front: String,
    sector_back: String,
    /// Corners in world space, in order.
    vertices: Vec<Vector3d>,
  },
  /// Light, `light.part`.
  Light {
    light_type: SceneLightType,
    /// Red, green, blue and alpha, before `brightness` multiplies them.
    color: [f32; 4],
    brightness: f32,
    range: f32,
    attenuation: [f32; 3],
    /// Cone angle of a spot light, in radians.
    cone: f32,
    virtual_size: f32,
    is_used_in_d3d: bool,
    /// Flags for baking, lighting at run time and the editor's other bits, without the fuzzy one.
    flags: u32,
    /// Index of the light's control in the light tool's controls.
    control: u32,
    /// Light animation it plays, empty for none.
    animation: String,
    falloff_texture: String,
    /// Points a fuzzy point light spreads over, in its own space; empty for any other light.
    fuzzy_points: Vec<Vector3d>,
  },
  /// Light flare, `glow.part`.
  Glow {
    radius: f32,
    shader: String,
    texture: String,
    flags: u16,
  },
  /// Spawn point, `spawn.part`, with an attached shape when its entity needs a volume.
  Spawn {
    spawn: SceneSpawnKind,
    attached: Option<SceneShape>,
  },
  /// Shape placed by the shape tool, `shape.part`.
  Shape { shape: SceneShape },
  /// Patrol path, `way.part`.
  Way {
    way_type: SceneWayType,
    points: Vec<SceneWayPoint>,
  },
  /// Placed particle effect, `ps.part`.
  Particle {
    /// Effect it plays, a definition of `particles.xr`.
    reference: String,
    /// Game modes it plays in, one bit each.
    game_types: u16,
  },
  /// Placed sound, `sound_src.part`.
  SoundSource {
    /// Sound it plays: a path below the game's sounds, without its extension.
    sound: String,
    flags: u32,
    /// Position of the sound, which the object's transform does not move.
    position: Vector3d,
    volume: f32,
    frequency: f32,
    min_distance: f32,
    max_distance: f32,
    max_ai_distance: f32,
    /// Pause between playings, in seconds.
    random_pause: Vector2d,
    /// Hours of the game's day it plays in, in seconds from midnight.
    active_time: Vector2d,
    /// Duration of one playing, in seconds.
    play_time: Vector2d,
  },
  /// Reverb volume, `sound_env.part`, whose first box splits the inner environment from the outer.
  SoundEnvironment {
    shape: SceneShape,
    inner: String,
    outer: String,
  },
  /// Volumetric fog, `fog_volume.part`.
  FogVolume {
    shape: SceneShape,
    /// Profile of an emitter; absent for an occlusion volume.
    profile: Option<String>,
    /// Number shared by the volumes that export together; absent for an ungrouped volume.
    group: Option<u32>,
  },
  /// Group, `group.part`, whose members are described under their own tools.
  Group {
    /// Number of described objects that name this group.
    members: u32,
  },
}

impl SceneObjectProperties {
  /// Returns what the object places, which the outliner's filter searches beside its name.
  ///
  /// That is the library object of a scene object, the effect of a particle or the section of a spawned entity, and
  /// `None` for any other kind.
  pub(crate) fn get_placed(&self) -> Option<&str> {
    match self {
      Self::SceneObject { reference, .. } | Self::Particle { reference, .. } => Some(reference),
      Self::Spawn {
        spawn: SceneSpawnKind::Entity { section, .. },
        ..
      } => Some(section),
      Self::Spawn { .. }
      | Self::Sector { .. }
      | Self::Portal { .. }
      | Self::Light { .. }
      | Self::Glow { .. }
      | Self::Shape { .. }
      | Self::Way { .. }
      | Self::SoundSource { .. }
      | Self::SoundEnvironment { .. }
      | Self::FogVolume { .. }
      | Self::Group { .. } => None,
    }
  }
}

impl From<&EditableSectorObject> for SceneObjectProperties {
  fn from(sector: &EditableSectorObject) -> Self {
    Self::Sector {
      color: sector.color,
      is_default: sector.is_default,
      map_index: (sector.map_index != EditableSectorObject::NO_MAP).then_some(sector.map_index),
      items: sector.items.iter().map(SceneSectorItem::from).collect(),
    }
  }
}

impl From<&EditablePortalObject> for SceneObjectProperties {
  fn from(portal: &EditablePortalObject) -> Self {
    Self::Portal {
      sector_front: portal.sector_front.clone(),
      sector_back: portal.sector_back.clone(),
      vertices: portal.vertices.clone(),
    }
  }
}

impl From<&EditableLightObject> for SceneObjectProperties {
  fn from(light: &EditableLightObject) -> Self {
    Self::Light {
      light_type: SceneLightType::of(light.kind),
      color: light.color,
      brightness: light.brightness,
      range: light.range,
      attenuation: light.attenuation,
      cone: light.cone,
      virtual_size: light.virtual_size,
      is_used_in_d3d: light.use_in_d3d,
      flags: light.flags,
      control: light.control,
      animation: light.animation.clone(),
      falloff_texture: light.falloff_texture.clone(),
      fuzzy_points: light
        .fuzzy
        .as_ref()
        .map(|fuzzy| fuzzy.points.clone())
        .unwrap_or_default(),
    }
  }
}

impl From<&EditableGlowObject> for SceneObjectProperties {
  fn from(glow: &EditableGlowObject) -> Self {
    Self::Glow {
      radius: glow.radius,
      shader: glow.shader.clone(),
      texture: glow.texture.clone(),
      flags: glow.flags,
    }
  }
}

impl From<&EditableSpawnPointObject> for SceneObjectProperties {
  fn from(spawn: &EditableSpawnPointObject) -> Self {
    Self::Spawn {
      spawn: SceneSpawnKind::from(&spawn.kind),
      attached: spawn
        .attached
        .as_ref()
        .map(|attached| SceneShape::from(&attached.shape)),
    }
  }
}

impl From<&EditableShapeObject> for SceneObjectProperties {
  fn from(shape: &EditableShapeObject) -> Self {
    Self::Shape {
      shape: SceneShape::from(&shape.shape),
    }
  }
}

impl From<&EditableWayObject> for SceneObjectProperties {
  fn from(way: &EditableWayObject) -> Self {
    Self::Way {
      way_type: SceneWayType::of(way.kind),
      points: way.points.iter().map(SceneWayPoint::from).collect(),
    }
  }
}

impl From<&EditableParticleObject> for SceneObjectProperties {
  fn from(particle: &EditableParticleObject) -> Self {
    Self::Particle {
      reference: particle.reference.clone(),
      game_types: particle.game_types,
    }
  }
}

impl From<&EditableSoundSourceObject> for SceneObjectProperties {
  fn from(sound: &EditableSoundSourceObject) -> Self {
    Self::SoundSource {
      sound: sound.sound.clone(),
      flags: sound.flags,
      position: sound.position,
      volume: sound.volume,
      frequency: sound.frequency,
      min_distance: sound.min_distance,
      max_distance: sound.max_distance,
      max_ai_distance: sound.max_ai_distance,
      random_pause: sound.random_pause,
      active_time: sound.active_time,
      play_time: sound.play_time,
    }
  }
}

impl From<&EditableSoundEnvironmentObject> for SceneObjectProperties {
  fn from(environment: &EditableSoundEnvironmentObject) -> Self {
    Self::SoundEnvironment {
      shape: SceneShape::from(&environment.shape),
      inner: environment.inner.clone(),
      outer: environment.outer.clone(),
    }
  }
}

impl From<&EditableFogVolumeObject> for SceneObjectProperties {
  fn from(volume: &EditableFogVolumeObject) -> Self {
    Self::FogVolume {
      shape: SceneShape::from(&volume.shape),
      profile: volume.get_profile().map(str::to_owned),
      group: (volume.group != EditableFogVolumeObject::UNGROUPED).then_some(volume.group),
    }
  }
}
