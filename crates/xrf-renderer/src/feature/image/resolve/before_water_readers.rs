/// Readers, other than the temporal resolve, of the frame's copy from before the water: ray reconstruction, to separate
/// the transparent layers.
///
/// The refractive water shares the copy when it exists, and otherwise makes its own only when some of its water shows.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BeforeWaterReaders {
  pub is_guided: bool,
}
