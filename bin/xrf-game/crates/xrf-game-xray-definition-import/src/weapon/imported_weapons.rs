use xrf_collections::{BTreeMap, BTreeSet};

use crate::import::definition_text::DefinitionText;
use crate::weapon::weapon_hud_use::WeaponHudUse;

/// Firearms of a tree with the launchers under their barrels, and what the other weapon files take from them.
#[derive(Debug)]
pub(crate) struct ImportedWeapons {
  /// File of the firearms and the launchers.
  pub(crate) text: DefinitionText,
  /// Needs from each hud section, by its name, to which weapons that are no guns add theirs.
  pub(crate) huds: BTreeMap<String, WeaponHudUse>,
  /// Names of the launchers.
  pub(crate) launchers: BTreeSet<String>,
}
