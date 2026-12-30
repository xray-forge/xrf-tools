use serde::Serialize;
use xray_gamemtl::GameMtlMaterial;

/// Effect of a game material on an actor crashing on it (`SGameMtl`'s physics and damage factors).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CollisionMaterial {
  /// Share of the speed along the surface that counts as contact speed (`fPHFriction`).
  pub friction: f32,
  /// Factor on the contact speed (`fBounceDamageFactor`).
  pub bounce_damage_factor: f32,
  /// Whether the actor passes into the material, which counts the whole speed (`flPassable`).
  pub is_passable: bool,
  /// Whether the material burns, for which a body may name another damage type of its crash (`flInjurious`).
  pub is_injurious: bool,
}

impl CollisionMaterial {
  /// Material missing from the library, with the values of `SGameMtl`'s constructor.
  pub const UNKNOWN: Self = Self {
    friction: 1.0,
    bounce_damage_factor: 1.0,
    is_passable: false,
    is_injurious: false,
  };

  /// Returns the contact speed of a landing at `fall` m/s into the surface and `slide` m/s along it
  /// (`UpdateStaticDamage`).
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
