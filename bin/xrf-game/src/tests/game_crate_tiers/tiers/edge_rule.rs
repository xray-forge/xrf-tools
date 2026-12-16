use std::fmt::{self, Display, Formatter};

/// What a refused edge prints below itself: the rule it breaks, then its fixes in order, best first.
pub(crate) struct EdgeRule {
  pub(crate) rule: &'static str,
  pub(crate) fixes: &'static [&'static str],
}

impl Display for EdgeRule {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.rule)?;

    if !self.fixes.is_empty() {
      formatter.write_str(" Fix it by, in order:")?;
    }

    for (index, fix) in self.fixes.iter().enumerate() {
      write!(formatter, "\n  {}. {fix}", index + 1)?;
    }

    Ok(())
  }
}
