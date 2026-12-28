use xray_spawn::SpawnId;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::world_sound::WorldSound;

/// Zone of a level that plays sound (`CCustomZone`), positioned in engine space.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldZoneSound {
  /// Spawn id, used to switch a campfire and to slow a zone down.
  pub id: SpawnId,
  /// Helper id of the level object; `None` when the level's objects could not be listed.
  pub object: Option<u32>,
  pub position: [f32; 3],
  /// Sound looped while the zone's idle plays; `None` when its section names none.
  pub idle: Option<WorldSound>,
  /// Whether the zone is a campfire (`CZoneCampfire`), whose idle follows its switching.
  pub is_campfire: bool,
  /// Campfire's `disabled_sound`, looped while it is out.
  pub disabled: Option<WorldSound>,
  /// Object motion a torrid zone follows (`motion_name`).
  pub motion: Option<String>,
}

impl WorldZoneSound {
  /// Returns the sound kind: a campfire, or any other zone.
  pub fn get_kind(&self) -> WorldSoundKind {
    if self.is_campfire {
      WorldSoundKind::Campfire
    } else {
      WorldSoundKind::Anomaly
    }
  }
}
