use xrf_ini::IniSection;

/// Kind of a spawn point, `CSpawnPoint::EPointType`, with its own fields.
#[derive(Clone, Debug, PartialEq)]
pub enum EditableSpawnPointKind {
  /// `ptRPoint`: a respawn place of a multiplayer team, artefact or item, exported into `level.game`.
  RespawnPoint {
    team: u8,
    /// `ERPpointType`: an actor, artefact or item spawn.
    kind: u8,
    /// Game modes the point serves, one bit each.
    game_types: u16,
    /// Item preset of an item spawn, `rp_profile`.
    profile: String,
  },
  /// `ptEnvMod`: a local override of the weather, exported into `level.env_mod`.
  EnvironmentModifier {
    radius: f32,
    power: f32,
    view_distance: f32,
    /// Colours as packed `0xAARRGGBB` words; the export turns each into three floats.
    fog_color: u32,
    fog_density: f32,
    ambient_color: u32,
    sky_color: u32,
    hemi_color: u32,
    /// Values the engine mixes in, one bit each.
    flags: u16,
  },
  /// `ptSpawnPoint`: a server entity, saved as `SSpawnData` in `[object_N_spawndata]`. The build exports its packet
  /// into `level.spawn`, or `level_rs.spawn` when
  /// [`EditableSpawnPointObject::RESPAWN_ENTITY`](crate::EditableSpawnPointObject::RESPAWN_ENTITY) is set.
  Entity {
    /// Config section the entity is created from, `name`.
    section: String,
    /// `fl`: [`EditableSpawnPointObject::RESPAWN_ENTITY`](crate::EditableSpawnPointObject::RESPAWN_ENTITY) or none.
    flags: u8,
    /// Packet of `Spawn_Write` through `SIniFileStream`, one numbered field per value, as stored.
    data: IniSection,
  },
}
