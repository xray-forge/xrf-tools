use serde::Serialize;
use xrf_renderer_contract::RenderLoadFailure;

use crate::contract::level::world_sector_skip::WorldSectorSkip;

/// Parts of a viewport's level that could not be drawn as asked: drawables left out of the resident sectors, unreadable
/// sectors and unreadable spawned models.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldLevelFindings {
  pub skipped: Vec<WorldSectorSkip>,
  pub sectors: Vec<RenderLoadFailure>,
  pub models: Vec<RenderLoadFailure>,
}
