use xrf_game_contract::Hit;

/// What a hit did to a creature: the health it would lose (`m_fHealthLost`), the stamina it costs (its power by the
/// condition's `power_hit_part`, `m_fDeltaPower`), the size of the wound it opened or widened (`AddWound`, none for a
/// kind opening none or a creature already dead), and the health the creature stands at after the step applied every
/// hit and bleeding of its tick, which the last chance or a pause in harm may have spared.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamage {
  pub hit: Hit,
  pub lost: f32,
  pub power_lost: f32,
  pub wound: f32,
  pub health: f32,
}
