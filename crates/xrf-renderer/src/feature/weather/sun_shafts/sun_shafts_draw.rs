/// Draw of the sun's shafts: the half-size march, or a composite.
///
/// `Added` adds the light to the frame. `Over` serves the authored levels: it writes the frame into another target with
/// the shafts added to its display values, as the engine does (`fs_sun_shafts_over`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SunShaftsDraw {
  March,
  Added,
  Over,
}
