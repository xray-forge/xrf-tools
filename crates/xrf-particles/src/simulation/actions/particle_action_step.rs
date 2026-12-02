use crate::simulation::particle_engine_profile::ParticleEngineProfile;

/// What `ParticleManager::Update` hands each action in turn: the step and the last `KillOld` age.
pub(crate) struct ParticleActionStep<'a> {
  pub dt: f32,
  pub kill_old_time: f32,
  pub profile: &'a ParticleEngineProfile,
}

impl<'a> ParticleActionStep<'a> {
  /// `P_MAXFLOAT`: a radius at or past this is unlimited, which actions test to skip their distance check.
  pub(crate) const MAX_FLOAT: f32 = 1.0e16;

  /// `kill_old_time`'s value before any `KillOld` runs.
  pub(crate) const DEFAULT_KILL_OLD_TIME: f32 = 1.0;

  pub(crate) fn new(dt: f32, profile: &'a ParticleEngineProfile) -> Self {
    Self {
      dt,
      kill_old_time: Self::DEFAULT_KILL_OLD_TIME,
      profile,
    }
  }
}
