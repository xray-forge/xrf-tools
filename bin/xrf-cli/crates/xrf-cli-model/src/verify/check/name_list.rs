use std::fmt::{Display, Formatter, Result as FormatResult};

/// Names in a message: the first few, then how many more there are.
pub(crate) struct NameList<'a>(pub(crate) &'a [String]);

impl NameList<'_> {
  const SHOWN: usize = 5;
}

impl Display for NameList<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    let shown: &[String] = &self.0[..self.0.len().min(Self::SHOWN)];

    write!(formatter, "{}", shown.join(", "))?;

    if self.0.len() > shown.len() {
      write!(formatter, " and {} more", self.0.len() - shown.len())?;
    }

    Ok(())
  }
}
