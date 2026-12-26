use xrf_engine_target::XrayEngine;

/// Step length of an engine: 33 ms in the vanilla engine, and 33 ms times `particle_update_mod` in the extended one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleEngineProfile {
  engine: XrayEngine,
  update_coefficient: f32,
}

impl ParticleEngineProfile {
  /// `uDT_STEP` and `CPEDef::m_uStep`: the base step of both engines, in milliseconds.
  pub const BASE_STEP_MILLISECONDS: u32 = 33;

  /// Default of `ps_particle_update_coeff`.
  pub const DEFAULT_UPDATE_COEFFICIENT: f32 = 1.0;

  /// Console bounds of `particle_update_mod`.
  pub const UPDATE_COEFFICIENT_RANGE: (f32, f32) = (0.04, 10.0);

  /// Creates a profile. The coefficient is clamped to the console's bounds, and only the extended engine uses it.
  pub fn new(engine: XrayEngine, update_coefficient: f32) -> Self {
    Self {
      engine,
      update_coefficient: update_coefficient.clamp(Self::UPDATE_COEFFICIENT_RANGE.0, Self::UPDATE_COEFFICIENT_RANGE.1),
    }
  }

  pub fn get_engine(&self) -> XrayEngine {
    self.engine
  }

  /// Returns `ps_particle_update_coeff` on the extended engine, or one on the vanilla engine, which has no such value.
  pub fn get_update_coefficient(&self) -> f32 {
    match self.engine {
      XrayEngine::Vanilla => Self::DEFAULT_UPDATE_COEFFICIENT,
      XrayEngine::Extended => self.update_coefficient,
    }
  }

  /// Returns the milliseconds of one step, truncated as the engine casts them: `uDT_STEP`, `GetUStep`.
  pub fn get_step_milliseconds(&self) -> u32 {
    match self.engine {
      XrayEngine::Vanilla => Self::BASE_STEP_MILLISECONDS,
      XrayEngine::Extended => ((Self::BASE_STEP_MILLISECONDS as f32 * self.update_coefficient) as u32).max(1),
    }
  }

  /// Returns the seconds each step simulates: `fDT_STEP`, `GetFStep`.
  pub fn get_step_seconds(&self) -> f32 {
    let base: f32 = Self::BASE_STEP_MILLISECONDS as f32 / 1000.0;

    match self.engine {
      XrayEngine::Vanilla => base,
      XrayEngine::Extended => base * self.update_coefficient,
    }
  }
}

impl Default for ParticleEngineProfile {
  fn default() -> Self {
    Self::new(XrayEngine::default(), Self::DEFAULT_UPDATE_COEFFICIENT)
  }
}

#[cfg(test)]
mod tests {
  use xrf_engine_target::XrayEngine;

  use super::ParticleEngineProfile;

  #[test]
  fn steps_by_33_milliseconds_on_the_vanilla_engine_whatever_the_coefficient() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::new(XrayEngine::Vanilla, 2.0);

    assert_eq!(profile.get_step_milliseconds(), 33);
    assert_eq!(profile.get_step_seconds(), 0.033);
    assert_eq!(profile.get_update_coefficient(), 1.0);
  }

  #[test]
  fn scales_steps_by_the_coefficient_truncating_milliseconds_on_the_extended_engine() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::new(XrayEngine::Extended, 0.5);

    assert_eq!(profile.get_step_milliseconds(), 16);
    assert_eq!(profile.get_step_seconds(), 0.033 * 0.5);
  }

  #[test]
  fn clamps_the_coefficient_to_the_console_bounds() {
    assert_eq!(
      ParticleEngineProfile::new(XrayEngine::Extended, 0.0).get_update_coefficient(),
      0.04
    );
  }
}
