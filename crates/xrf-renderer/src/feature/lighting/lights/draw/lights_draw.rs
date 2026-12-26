use crate::feature::lighting::lights::contact::light_contact::LightContact;

/// Options of one frame's light draw.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightsDraw {
  /// Whether the marched contact shadows are read.
  pub contact: LightContact,
  /// Whether the specular is split into the specular target, the pass's second.
  pub is_split: bool,
}
