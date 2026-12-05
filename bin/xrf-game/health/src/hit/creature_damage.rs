use crate::hit::creature_hit::CreatureHit;

/// What a hit took from a creature: the health it would lose (`m_fHealthLost`) and the health it stands at after the
/// step applied every hit of its tick, which the last chance or a pause in harm may have spared.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamage {
  pub hit: CreatureHit,
  pub lost: f32,
  pub health: f32,
}
