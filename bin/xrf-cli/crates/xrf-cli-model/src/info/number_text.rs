/// Text of what a model holds, rounded so that most numbers that an editor writes a little differently read alike.
pub(crate) struct NumberText;

impl NumberText {
  /// Formats a number with `decimals` places, and never as a negative zero.
  pub(crate) fn format(value: f64, decimals: usize) -> String {
    let text: String = format!("{value:.decimals$}");

    match text.strip_prefix('-') {
      Some(zero) if zero.chars().all(|it| matches!(it, '0' | '.')) => String::from(zero),
      _ => text,
    }
  }

  /// Formats three numbers with three places each, which is a place in metres to the millimetre.
  pub(crate) fn format_place(place: [f64; 3]) -> String {
    place.map(|it| Self::format(it, 3)).join(" ")
  }
}
