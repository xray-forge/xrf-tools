use serde::Serialize;
use xrf_gamemtl::GameMtlMaterial;

/// What a game material does to the actor crashing on it (`SGameMtl`'s physics and damage factors).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CollisionMaterial {
  /// Share of the speed along the surface that counts against it (`fPHFriction`).
  pub friction: f32,
  /// On the speed a contact counts at (`fBounceDamageFactor`).
  pub bounce_damage_factor: f32,
  /// Whether the actor passes into it, which counts the whole speed (`flPassable`).
  pub is_passable: bool,
  /// Whether it burns, making a crash on it radiation, not a strike (`flInjurious`).
  pub is_injurious: bool,
}

impl CollisionMaterial {
  /// A material the library lacks, as `SGameMtl`'s constructor makes one.
  pub const UNKNOWN: Self = Self {
    friction: 1.0,
    bounce_damage_factor: 1.0,
    is_passable: false,
    is_injurious: false,
  };

  /// `UpdateStaticDamage`: the speed a contact at `fall` m/s into the surface and `slide` along it counts at; one
  /// passed into counts the whole speed.
  pub fn get_contact_speed(&self, fall: f32, slide: f32) -> f32 {
    let speed: f32 = if self.is_passable {
      fall.hypot(slide)
    } else {
      (slide * self.friction).max(fall)
    };

    speed * self.bounce_damage_factor
  }
}

impl From<&GameMtlMaterial> for CollisionMaterial {
  fn from(material: &GameMtlMaterial) -> Self {
    Self {
      friction: material.ph_friction,
      bounce_damage_factor: material.bounce_damage_factor,
      is_passable: material.is_passable(),
      is_injurious: material.flags & GameMtlMaterial::FLAG_INJURIOUS != 0,
    }
  }
}
