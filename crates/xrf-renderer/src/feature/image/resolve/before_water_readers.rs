/// What besides the temporal resolve reads the resolve's copy of the frame as it stood before the water: ray
/// reconstruction, telling the transparent layers apart by it where it reads its guides. The refractive water shares
/// the copy where one is taken, and otherwise copies the frame itself only where any of its water shows.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BeforeWaterReaders {
  pub is_guided: bool,
}
