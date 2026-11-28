use std::sync::Arc;

/// A visual asked to be read: its name, and the flat colour its model is drawn in without textures, numbered in the
/// order the visuals were asked.
#[derive(Clone, Debug)]
pub(crate) struct AskedVisual {
  pub name: Arc<str>,
  pub color: u16,
}
