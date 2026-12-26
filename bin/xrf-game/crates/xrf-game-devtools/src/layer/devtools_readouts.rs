/// Places of the readouts in a build: frame readout in the top left, camera readout in the bottom right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsReadouts {
  pub frame: Option<egui::Rect>,
  pub camera: Option<egui::Rect>,
}
