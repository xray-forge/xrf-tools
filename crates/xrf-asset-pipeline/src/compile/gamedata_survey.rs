use std::collections::BTreeMap;

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

use crate::compile::gamedata_profile::GamedataProfile;
use crate::compile::gamedata_survey_row::GamedataSurveyRow;
use crate::rule::{AssetRefusal, AssetRule};

/// How a rawdata tree stands against a gamedata compiled from it, by kind and by level, with nothing built or written:
/// what a compile would build, and what it may be asked to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataSurvey {
  /// The profile the gamedata was compiled with; none where nothing was compiled into it.
  pub profile: Option<GamedataProfile>,
  /// Every unit, by its rule.
  pub kinds: BTreeMap<AssetRule, GamedataSurveyRow>,
  /// The units of each level's directory, the level's own among them, by the level's name.
  pub levels: BTreeMap<String, GamedataSurveyRow>,
  /// The files of the rawdata no compile takes, with why.
  pub refused: Vec<AssetRefusal>,
  /// The files of the gamedata no file of the rawdata gives.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub orphans: Vec<XrayLogicalPath>,
}
