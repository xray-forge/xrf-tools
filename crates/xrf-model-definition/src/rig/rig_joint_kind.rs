/// Kind of a bone's movement against its parent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RigJointKind {
  /// Not at all.
  #[default]
  Rigid,
  /// It turns about each axis that has a limit.
  Ball,
  /// It spins about Z and steers about X.
  Wheel,
  /// It slides along Z and turns about it.
  Slider,
  /// Nothing holds it.
  Free,
}

impl RigJointKind {
  pub(crate) const ALL: [Self; 5] = [Self::Rigid, Self::Ball, Self::Wheel, Self::Slider, Self::Free];

  /// Returns how the bone moves, for a person.
  pub(crate) const fn get_description(self) -> &'static str {
    match self {
      Self::Rigid => "Not at all.",
      Self::Ball => "It turns about each axis that has a limit.",
      Self::Wheel => "It spins about Z, and steers about X within the limit.",
      Self::Slider => "It slides along Z, and turns about Z, within the limits.",
      Self::Free => "Nothing holds it.",
    }
  }

  /// Finds the kind that a definition names by `word`.
  pub(crate) fn find_by_word(word: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|it| it.as_word() == word)
  }

  /// Returns the word a definition names the kind by.
  pub(crate) const fn as_word(self) -> &'static str {
    match self {
      Self::Rigid => "rigid",
      Self::Ball => "ball",
      Self::Wheel => "wheel",
      Self::Slider => "slider",
      Self::Free => "free",
    }
  }
}
