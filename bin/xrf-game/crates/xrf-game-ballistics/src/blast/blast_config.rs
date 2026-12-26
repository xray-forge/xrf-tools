use serde::Serialize;
use xrf_game_config::ConfigReader;
use xrf_game_contract::HitKind;

/// Blast wave of an exploding section (`CExplosive::Load`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BlastConfig {
  /// Reach in metres (`blast_r`).
  pub radius: f32,
  /// Hit power at the centre (`blast`).
  pub power: f32,
  /// Impulse in N·s at the centre (`blast_impulse`).
  pub impulse: f32,
  /// Upward length added to the unit direction away from the blast (`up_throw_factor`).
  pub up_throw: f32,
  /// Kind of its hits (`hit_type_blast`).
  pub kind: HitKind,
}

impl BlastConfig {
  const RADIUS_KEY: &'static str = "blast_r";

  const KIND_KEY: &'static str = "hit_type_blast";

  /// Reads the blast of `section`, or `None` when `blast_r` is not above 0, as for a smoke grenade, or when the hit
  /// kind is unknown, which is an issue.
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
