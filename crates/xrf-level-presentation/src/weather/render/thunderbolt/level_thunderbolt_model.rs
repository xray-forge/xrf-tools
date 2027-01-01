use xrf_material::MaterialBlend;

use crate::weather::render::LevelWeatherModel;

/// Thunderbolt `lightning_model` and how its shader composites it.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelThunderboltModel {
  /// Model name under `meshes`, as written.
  pub name: String,
  pub mesh: LevelWeatherModel,
  pub blend: MaterialBlend,
}
