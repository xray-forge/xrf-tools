use serde::Serialize;
use xray_gamemtl::GameMtlMaterial;

/// Effect of a game material on a bullet meeting it (`SGameMtl`'s shoot factors).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BulletMaterial {
  /// Armour piercing a bullet needs to go through; at zero every bullet passes untouched (`fShootFactor`).
  pub shoot_factor: f32,
  /// Speed in m/s a bullet loses per metre inside (`fDensityFactor`).
  pub density_factor: f32,
  /// Whether bullets never ricochet off it (`flNoRicoshet`).
  pub is_ricochet_blocked: bool,
}

impl BulletMaterial {
  /// Material missing from the library, in which every bullet that cannot pierce it sticks.
  pub const UNKNOWN: Self = Self {
    shoot_factor: 1.0,
    density_factor: 0.0,
    is_ricochet_blocked: false,
  };
}

impl From<&GameMtlMaterial> for BulletMaterial {
  fn from(material: &GameMtlMaterial) -> Self {
    Self {
      shoot_factor: material.shoot_factor,
      density_factor: material.get_density_factor(),
      is_ricochet_blocked: material.flags & GameMtlMaterial::FLAG_NO_RICOCHET != 0,
    }
  }
}
