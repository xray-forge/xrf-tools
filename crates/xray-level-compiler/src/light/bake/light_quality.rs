use serde::{Deserialize, Serialize};
use xray_level::BuildPrjParams;

use crate::light::vertex::light_models::LightModels;

/// Quality of a level's light.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LightQuality {
  /// Lights and sample counts of `build.prj`, as the editor generated them.
  #[default]
  Scene,
  /// Quick estimate with the sun regenerated at quality 1 (9 lights), 3 lightmap texels a metre, and one sample for
  /// each texel and each multi-use model's vertex.
  ///
  /// The sky keeps the scene's quality: it costs little beside the lightmaps, and fewer directions darken the grass and
  /// low bushes.
  Draft,
}

impl LightQuality {
  /// Every choice, in command line order.
  pub const ALL: [Self; 2] = [Self::Scene, Self::Draft];

  /// Returns the command line name, `scene` or `draft`.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Scene => "scene",
      Self::Draft => "draft",
    }
  }

  /// Returns the choice with the given [`Self::get_name`], or `None` for an unknown name.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|quality| quality.get_name() == name)
  }

  /// Returns the `xrf_geometry::Sky` quality to regenerate the sun at, or `None` to keep `build.prj`'s sun.
  pub(crate) fn get_sun_quality(self) -> Option<u8> {
    match self {
      Self::Scene => None,
      Self::Draft => Some(1),
    }
  }

  /// Returns the lightmap texels a metre: 3 at [`Self::Draft`], otherwise `project_density`.
  pub(crate) fn get_pixels_per_meter(self, project_density: f32) -> f32 {
    match self {
      Self::Scene => project_density,
      Self::Draft => 3.0,
    }
  }

  /// Returns the samples a lightmap texel: 1 at [`Self::Draft`], otherwise `project_samples`.
  pub(crate) fn get_jitter_samples(self, project_samples: u32) -> u32 {
    match self {
      Self::Scene => project_samples,
      Self::Draft => 1,
    }
  }

  /// Returns the samples a multi-use model's vertex.
  ///
  /// It is `LightModels::DRAFT_SAMPLES` at [`Self::Draft`] or when `params` ask for a draft, otherwise
  /// `LightModels::SAMPLES`.
  pub fn get_model_samples(self, params: &BuildPrjParams) -> u32 {
    if self == Self::Draft || params.is_draft() {
      LightModels::DRAFT_SAMPLES
    } else {
      LightModels::SAMPLES
    }
  }
}
