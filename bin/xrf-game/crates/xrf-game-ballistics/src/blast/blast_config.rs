use serde::Serialize;
use xrf_game_config::ConfigReader;
use xrf_game_contract::HitKind;

/// How an exploding section's blast wave hits (`CExplosive::Load`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BlastConfig {
  /// Metres it reaches (`blast_r`).
  pub radius: f32,
  /// Hit power at its centre (`blast`).
  pub power: f32,
  /// Impulse in N·s at its centre (`blast_impulse`).
  pub impulse: f32,
  /// How much more it throws up than away, a length added to a unit one (`up_throw_factor`).
  pub up_throw: f32,
  /// What its hits are (`hit_type_blast`).
  pub kind: HitKind,
}

impl BlastConfig {
  const RADIUS_KEY: &'static str = "blast_r";

  const KIND_KEY: &'static str = "hit_type_blast";

  /// Reads how `section` blasts; `None` for one that reaches nowhere, as a smoke grenade, or names no kind of hit,
  /// which is its issue.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>) -> Option<Self> {
    let radius: f32 = section.read(Self::RADIUS_KEY).filter(|radius| *radius > 0.0)?;
    let name: String = section.require(Self::KIND_KEY)?;
    let Some(kind) = HitKind::find(&name) else {
      section.push_key(Self::KIND_KEY, format!("'{name}' is no kind of hit"));

      return None;
    };

    Some(Self {
      radius,
      power: section.require_or("blast", 0.0),
      impulse: section.require_or("blast_impulse", 0.0),
      up_throw: section.require_or("up_throw_factor", 0.0),
      kind,
    })
  }
}
