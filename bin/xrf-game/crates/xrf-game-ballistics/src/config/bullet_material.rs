use serde::Serialize;
use xrf_gamemtl::GameMtlMaterial;

/// What a game material does to a bullet meeting it (`SGameMtl`'s shoot factors).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BulletMaterial {
  /// Armour piercing a bullet needs to go through; zero lets every bullet pass untouched (`fShootFactor`).
  pub shoot_factor: f32,
  /// Speed a bullet loses a metre inside it (`fDensityFactor`).
  pub density_factor: f32,
  /// Whether no bullet ricochets off it (`flNoRicoshet`).
  pub is_ricochet_blocked: bool,
}

impl BulletMaterial {
  /// A material the library lacks, which every bullet that cannot pierce it sticks in.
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
