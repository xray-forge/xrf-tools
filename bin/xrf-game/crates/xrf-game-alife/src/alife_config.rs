use crate::alife_data::AlifeData;
use crate::settings::alife_settings::AlifeSettings;

/// What A-Life reads and no step writes, kept by the game in its static data: the `[alife]` settings read from the
/// configs at the game's start, and the data read once from the tree and shared.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlifeConfig {
  pub settings: AlifeSettings,
  pub data: AlifeData,
}
