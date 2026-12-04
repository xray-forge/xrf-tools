use crate::hit::bullet_surface::BulletSurface;

/// One thing a traced line meets, a level face or a body's bone shape, as `CObjectSpace::RayQuery` sorts its results:
/// how far along the line, the game material id and the surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BulletContact {
  pub(crate) distance: f32,
  pub(crate) material: u16,
  pub(crate) surface: BulletSurface,
}
