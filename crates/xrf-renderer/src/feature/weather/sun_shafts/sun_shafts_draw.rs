/// What a draw of the sun's shafts does: the half-size march; the composite adding its light to the frame; or, at the
/// authored levels, the composite writing the frame over from a copy of it, the shafts added to its display values as
/// the engine adds them (`fs_sun_shafts_over`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SunShaftsDraw {
  March,
  Added,
  Over,
}
