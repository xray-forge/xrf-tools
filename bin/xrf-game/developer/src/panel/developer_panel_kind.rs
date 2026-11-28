/// The developer layer's panels, each a window over the game opened by the console's `panel` command.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DeveloperPanelKind {
  /// The view's recent frame times as a strip of bars, with their median and p99.
  Frame,
}

impl DeveloperPanelKind {
  /// Every panel, in the order they are listed and first placed.
  pub const ALL: [Self; 1] = [Self::Frame];

  /// The name the console opens it by.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Frame => "frame",
    }
  }

  /// The title its window shows.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::Frame => "Frame times",
    }
  }

  /// The panel `name` names, as the console's `panel` takes it, case aside.
  pub fn of_name(name: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|kind| kind.get_name().eq_ignore_ascii_case(name))
  }
}
