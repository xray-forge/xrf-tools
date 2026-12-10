use std::num::NonZeroU32;

/// One binding a shipped shader declares.
pub(crate) struct ShippedBinding {
  pub name: String,
  pub ty: wgpu::BindingType,
  /// How many it holds where it is an array, one picture as a bench binds it.
  pub count: Option<NonZeroU32>,
}
