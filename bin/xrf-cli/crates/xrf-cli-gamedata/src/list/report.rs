use std::time::Duration;

use serde::Serialize;
use xrf_cli_core::reports::SkippedMountReport;
use xrf_vfs::XrayPathCollision;

use crate::list::asset_listing::AssetListing;
use crate::list::gamedata_asset_report::GamedataAssetReport;
use crate::list::gamedata_mount_report::GamedataMountReport;

/// Report of `xray-gamedata list`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GamedataListReport {
  /// Files a mount holds but cannot reach, in the shape every report uses.
  collisions: Vec<XrayPathCollision>,
  #[serde(with = "xrf_units::duration_ms")]
  duration: Duration,
  entries: Vec<GamedataAssetReport>,
  /// Whether shadowed entries were requested, which tells an empty list from one not collected.
  is_shadowed_included: bool,
  mounts: Vec<GamedataMountReport>,
  origin: String,
  shadowed: Vec<GamedataAssetReport>,
  skipped: Vec<SkippedMountReport>,
}

impl GamedataListReport {
  pub(crate) fn new(listing: &AssetListing, is_shadowed_included: bool) -> Self {
    Self {
      collisions: listing.collisions.clone(),
      duration: listing.duration,
      entries: GamedataAssetReport::list(&listing.entries),
      is_shadowed_included,
      mounts: GamedataMountReport::list(&listing.mounts),
      origin: listing.origin.clone(),
      shadowed: GamedataAssetReport::list(&listing.shadowed),
      skipped: SkippedMountReport::list(&listing.skipped),
    }
  }
}
