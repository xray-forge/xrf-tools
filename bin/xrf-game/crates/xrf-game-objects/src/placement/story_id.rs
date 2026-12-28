use std::borrow::Borrow;
use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

/// Name that scripts and quests know one object by, as its world gives it. It is no placement key: both may read the
/// same and name two objects.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StoryId(Arc<str>);

impl StateSerialize for StoryId {
  /// Writes the text.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Arc::read(reader).map(Self)
  }
}

impl StoryId {
  pub fn new(name: &str) -> Self {
    Self(Arc::from(name))
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl Borrow<str> for StoryId {
  fn borrow(&self) -> &str {
    &self.0
  }
}

impl Display for StoryId {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.0)
  }
}
