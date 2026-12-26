use std::num::NonZeroU32;

/// Binding that a shipped shader declares.
pub(crate) struct ShippedBinding {
  pub name: String,
  pub ty: wgpu::BindingType,
  /// Length of a binding array, which a bench binds as one texture.
  pub count: Option<NonZeroU32>,
}
