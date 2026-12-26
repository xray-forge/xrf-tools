use xrf_renderer_contract::CameraView;

/// Way a view's grass ring is planted: through a lens, losing the farthest bands where the lists run out, or flat under
/// an orthographic camera, where a level map's tile plants all of its ground alike.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GrassRing {
  Lens,
  Flat,
}

impl GrassRing {
  /// Side of a detail slot in metres, `dm_slot_size`.
  pub(crate) const SLOT_METERS: f32 = 2.0;

  /// Returns the ring `camera` plants.
  pub(crate) fn of(camera: &CameraView) -> Self {
    if camera.is_orthographic() {
      Self::Flat
    } else {
      Self::Lens
    }
  }
}
