use xrf_collections::BTreeMap;

/// Settings of `level.ltx` that belong to the scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LevelMapSettings {
  /// `[map_usage] ver`.
  pub map_version: Option<String>,
  /// `EGameIDs` bits of the game types `[map_usage]` names; single player where it names none.
  pub game_types: u16,
  /// `[level_map] bound_rect`: the lowest x and z, then the highest.
  pub bounds: Option<[f32; 4]>,
  /// `[level_map] texture`.
  pub texture: Option<String>,
  /// `[sub_level_map]`: map part of each sector, by the sector's number.
  pub sector_maps: BTreeMap<u16, u8>,
  /// Lines of the sections the Build does not write itself, joined by line breaks, without blank and `;` lines.
  pub build_options: String,
  /// Names in `[map_usage]` that are no game type the Build writes.
  pub unknown_game_types: Vec<String>,
}
