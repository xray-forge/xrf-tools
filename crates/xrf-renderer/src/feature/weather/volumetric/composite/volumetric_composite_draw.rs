/// Draw of the volumetric composite.
///
/// `Added` adds the light to the frame. `Over` serves the authored levels: it writes the frame into another target with
/// the scattered light added to its display values, as the engine adds its shafts (`fs_volumetric_composite_over`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VolumetricCompositeDraw {
  Added,
  Over,
}
