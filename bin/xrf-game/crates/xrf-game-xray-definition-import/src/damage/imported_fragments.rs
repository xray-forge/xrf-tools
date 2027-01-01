/// Fragments that an explosion throws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImportedFragments {
  /// Count as the config gives it, perhaps with a fraction.
  pub(crate) count: f32,
  pub(crate) damage_type: &'static str,
}
