use crate::hit::creature_hit::CreatureHit;

/// What a hit did to a creature: the health it would lose (`m_fHealthLost`), the size of the wound it opened or widened
/// (`AddWound`, none for a kind opening none or a creature already dead), and the health the creature stands at after
/// the step applied every hit and bleeding of its tick, which the last chance or a pause in harm may have spared.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamage {
  pub hit: CreatureHit,
  pub lost: f32,
  pub wound: f32,
  pub health: f32,
}
