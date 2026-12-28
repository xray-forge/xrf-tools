use serde::Serialize;
use xray_gamemtl::GameMtlMaterial;

/// One game material.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveGameMtlMaterial {
  /// Id of the material in the library, which collision faces store instead of the name.
  pub id: u32,
  pub name: String,
  /// Description text, absent when the material has no description chunk.
  pub description: Option<String>,
  /// Names of the set flags.
  pub flags: Vec<String>,
  pub friction: f32,
  pub bouncing: f32,
  /// Share of a bullet let through, where 1 is straight through.
  pub shoot_factor: f32,
  /// Ease of walking through the material; below 1 the engine slows the walker down.
  pub flotation_factor: Option<f32>,
  /// Rate at which standing in the material costs health.
  pub injurious_speed: Option<f32>,
  /// Share of sound let through, where 1 is fully heard.
  pub sound_occlusion_factor: f32,
}

impl ArchiveGameMtlMaterial {
  /// Describes every material of a library, in library order.
  pub fn of_all(materials: &[GameMtlMaterial]) -> Vec<Self> {
    materials.iter().map(Self::of).collect()
  }

  /// Describes one material.
  fn of(material: &GameMtlMaterial) -> Self {
    Self {
      id: material.id,
      name: material.name.clone(),
      description: material.description.clone(),
      flags: material.get_named_flags().into_iter().map(ToOwned::to_owned).collect(),
      friction: material.ph_friction,
      bouncing: material.ph_bouncing,
      shoot_factor: material.shoot_factor,
      flotation_factor: material.flotation_factor,
      injurious_speed: material.injurious_speed,
      sound_occlusion_factor: material.sound_occlusion_factor,
    }
  }
}
