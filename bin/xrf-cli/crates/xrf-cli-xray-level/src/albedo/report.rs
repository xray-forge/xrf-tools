use serde::Serialize;

use crate::albedo::albedo_texture::AlbedoTexture;
use crate::albedo::level_albedo_summary::LevelAlbedoSummary;
use crate::albedo::level_albedo_survey::LevelAlbedoSurvey;

/// Report of `xray-level albedo`: a summary, then every texture.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelAlbedoReport<'a> {
  level: String,
  summary: LevelAlbedoSummary,
  textures: &'a [AlbedoTexture],
}

impl<'a> LevelAlbedoReport<'a> {
  pub(crate) fn new(level: String, survey: &'a LevelAlbedoSurvey, summary: LevelAlbedoSummary) -> Self {
    Self {
      level,
      summary,
      textures: &survey.textures,
    }
  }
}
