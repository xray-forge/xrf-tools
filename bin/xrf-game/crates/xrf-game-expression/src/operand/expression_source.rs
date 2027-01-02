/// Place that a value is read from while the game plays, which its first word names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionSource {
  /// What a fact holds.
  Fact,
  /// What the event waited for tells.
  Event,
  /// What the state machine was started with.
  Parameter,
  /// Object that has a name in the world.
  Object,
}

impl ExpressionSource {
  const WORDS: [(&'static str, Self); 4] = [
    ("fact", Self::Fact),
    ("event", Self::Event),
    ("param", Self::Parameter),
    ("object", Self::Object),
  ];

  /// Splits `text` at its first dot into the source and what is read from it: `fact.camp.robbed` is the fact
  /// `camp.robbed`. Returns `None` for a text that reads nothing, such as the name `camp.robbed`.
  pub fn split(text: &str) -> Option<(Self, &str)> {
    let (word, name) = text.split_once('.')?;

    Self::WORDS
      .into_iter()
      .find(|(source, _)| *source == word)
      .map(|(_, source)| (source, name))
  }
}
