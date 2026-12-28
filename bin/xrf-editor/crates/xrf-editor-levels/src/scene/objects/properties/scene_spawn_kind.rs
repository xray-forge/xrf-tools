use serde::Serialize;
use xray_editable_level::EditableSpawnPointKind;

use crate::scene::SceneSpawnField;

/// Kind of a spawn point, with its properties.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum SceneSpawnKind {
  /// Respawn position of a multiplayer team, artefact or item.
  RespawnPoint {
    team: u8,
    /// Type of the respawn point: actor, artefact or item.
    point_type: u8,
    /// Game modes it is used in, one bit each.
    game_types: u16,
    /// Item preset named by an item spawn.
    profile: String,
  },
  /// Local override of the weather.
  EnvironmentModifier {
    radius: f32,
    power: f32,
    view_distance: f32,
    /// Fog colour; every colour here is a packed `0xAARRGGBB` word.
    fog_color: u32,
    fog_density: f32,
    ambient_color: u32,
    sky_color: u32,
    hemi_color: u32,
    /// Values the engine mixes in, one bit each.
    flags: u16,
  },
  /// Server entity.
  Entity {
    /// Section the entity is created from.
    section: String,
    /// Whether the entity respawns in multiplayer, `fl`.
    flags: u8,
    /// Fields of the entity's packet, in saved order.
    data: Vec<SceneSpawnField>,
  },
}

impl From<&EditableSpawnPointKind> for SceneSpawnKind {
  fn from(kind: &EditableSpawnPointKind) -> Self {
    match kind {
      EditableSpawnPointKind::RespawnPoint {
        team,
        kind,
        game_types,
        profile,
      } => Self::RespawnPoint {
        team: *team,
        point_type: *kind,
        game_types: *game_types,
        profile: profile.clone(),
      },
      EditableSpawnPointKind::EnvironmentModifier {
        radius,
        power,
        view_distance,
        fog_color,
        fog_density,
        ambient_color,
        sky_color,
        hemi_color,
        flags,
      } => Self::EnvironmentModifier {
        radius: *radius,
        power: *power,
        view_distance: *view_distance,
        fog_color: *fog_color,
        fog_density: *fog_density,
        ambient_color: *ambient_color,
        sky_color: *sky_color,
        hemi_color: *hemi_color,
        flags: *flags,
      },
      EditableSpawnPointKind::Entity { section, flags, data } => Self::Entity {
        section: section.clone(),
        flags: *flags,
        data: data
          .get_fields()
          .iter()
          .map(|field| SceneSpawnField {
            key: field.key.clone(),
            value: field.value.clone(),
          })
          .collect(),
      },
    }
  }
}
