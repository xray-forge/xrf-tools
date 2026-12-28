/// Draw of the volumetric composite, by what it adds to the frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum VolumetricCompositeDraw {
  /// Light, as the froxels gather it.
  #[default]
  Light,
  /// Display values, as the engine adds its shafts (`fs_volumetric_composite_display`).
  Display,
}
