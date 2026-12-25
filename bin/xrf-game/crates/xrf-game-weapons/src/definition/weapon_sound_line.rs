use crate::definition::weapon_sound_layer::WeaponSoundLayer;

/// The layers one event of a weapon plays, by the field of its `sounds` that gives them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WeaponSoundLine<'a> {
  pub(crate) field: &'static str,
  pub(crate) layers: &'a [WeaponSoundLayer],
}
