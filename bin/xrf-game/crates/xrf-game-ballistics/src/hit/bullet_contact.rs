use crate::hit::bullet_surface::BulletSurface;

/// Level face or bone shape a traced line crosses, with its distance along the line and game material id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BulletContact {
  pub(crate) distance: f32,
  pub(crate) material: u16,
  pub(crate) surface: BulletSurface,
}
