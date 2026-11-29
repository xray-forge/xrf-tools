/// How wide a panel's window has been since it opened, as egui laid it out: the widest it would have been for its whole
/// content with the window's frame around it, whatever it was held to, which it is never drawn narrower than until shut
/// so it does not jitter as its content changes; and how much wider than the width it was held to it came out, its
/// scroll bar and spacing beside the content, which the next hold takes off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct DeveloperPanelWidth {
  pub widest: f32,
  pub excess: f32,
}
