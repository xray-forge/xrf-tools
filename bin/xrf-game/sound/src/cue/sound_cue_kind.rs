/// What made a sound cue, so presentation routes and scales it as X-Ray does that kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundCueKind {
  /// A step sound, scaled by the first-person step volume when played from the listener (`hud_step_sound_vol_k`).
  Footstep,
  /// A material's collide sound, as hard contacts play.
  Impact,
  /// A firearm's sound, scaled by the first-person hud volume when played from the listener (`hud_sound_vol_k`).
  Weapon,
}
