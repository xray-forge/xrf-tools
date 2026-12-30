use serde::Serialize;
use xrf_texture::{AlbedoVerdict, TextureAlbedo};

use crate::albedo::albedo_texture::AlbedoTexture;
use crate::albedo::level_albedo_survey::LevelAlbedoSurvey;

/// Report of `xray-level albedo`: a summary, then every texture.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelAlbedoReport<'a> {
  level: String,
  summary: LevelAlbedoSummary,
  textures: &'a [AlbedoTexture],
}

/// Summary of the level's textures, each counted once regardless of the area it covers.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelAlbedoSummary {
  /// Linear luminance range the verdicts judge by.
  pub floor: f64,
  pub ceiling: f64,
  pub surfaces: usize,
  pub unlit_surfaces: usize,
  pub textures: usize,
  pub measured: usize,
  pub dark: usize,
  pub within: usize,
  pub bright: usize,
  /// Median of the measured textures' medians.
  pub median_albedo: f64,
  /// Mean share of texels past each bound, over the measured textures.
  pub dark_share: f64,
  pub bright_share: f64,
  /// Median of the measured textures' coarse spreads, in stops.
  pub median_coarse_spread: f64,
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

impl LevelAlbedoSummary {
  pub(crate) fn of(survey: &LevelAlbedoSurvey) -> Self {
    let measured: Vec<&TextureAlbedo> = survey.textures.iter().filter_map(AlbedoTexture::get_albedo).collect();
    let count = |verdict: AlbedoVerdict| measured.iter().filter(|it| it.verdict == verdict).count();
    let mean = |share: fn(&TextureAlbedo) -> f64| {
      measured.iter().map(|it| share(it)).sum::<f64>() / measured.len().max(1) as f64
    };

    Self {
      floor: AlbedoVerdict::FLOOR,
      ceiling: AlbedoVerdict::CEILING,
      surfaces: survey.surfaces,
      unlit_surfaces: survey.unlit_surfaces,
      textures: survey.textures.len(),
      measured: measured.len(),
      dark: count(AlbedoVerdict::Dark),
      within: count(AlbedoVerdict::Within),
      bright: count(AlbedoVerdict::Bright),
      median_albedo: Self::median(measured.iter().map(|it| it.median).collect()),
      dark_share: mean(|it| it.dark_share),
      bright_share: mean(|it| it.bright_share),
      median_coarse_spread: Self::median(measured.iter().map(|it| it.coarse_spread).collect()),
    }
  }

  fn median(mut values: Vec<f64>) -> f64 {
    if values.is_empty() {
      return 0.0;
    }

    values.sort_unstable_by(f64::total_cmp);

    values[values.len() / 2]
  }
}
