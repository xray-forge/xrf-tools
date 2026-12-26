use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_vfs::XrayLogicalPath;

use crate::compile::gamedata_profile::GamedataProfile;
use crate::compile::gamedata_survey_row::GamedataSurveyRow;
use crate::rule::{AssetRefusal, AssetRule};

/// Counts of a rawdata tree's units by their state in a compiled gamedata, per rule and per level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataSurvey {
  /// Profile the gamedata was compiled with; `None` when nothing was compiled into it.
  pub profile: Option<GamedataProfile>,
  /// Every unit, by rule.
  pub kinds: BTreeMap<AssetRule, GamedataSurveyRow>,
  /// Units in each level's directory, including the level itself, by level name.
  pub levels: BTreeMap<String, GamedataSurveyRow>,
  /// Rawdata files that no compile takes, each with the reason.
  pub refused: Vec<AssetRefusal>,
  /// Gamedata files that no rawdata file gives.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub orphans: Vec<XrayLogicalPath>,
}
