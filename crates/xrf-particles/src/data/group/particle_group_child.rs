/// Event at which a group effect spawns a child effect (`CPGDef::SEffect`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleGroupChild {
  /// `m_OnPlayChildName`: one child follows each live particle.
  Play,
  /// `m_OnBirthChildName`: a free child starts at each particle's birth.
  Birth,
  /// `m_OnDeadChildName`: a free child starts at each particle's death.
  Death,
}
