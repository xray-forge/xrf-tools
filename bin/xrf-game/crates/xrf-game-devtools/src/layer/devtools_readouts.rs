/// Where a build showed the readouts: the frame readout top left, the camera readout bottom right, each when shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsReadouts {
  pub frame: Option<egui::Rect>,
  pub camera: Option<egui::Rect>,
}
