use std::fmt::Display;

use crate::output_kind::OutputKind;

/// One message, rendered and kept.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutputRecord {
  kind: OutputKind,
  message: String,
}

impl OutputRecord {
  pub fn new(kind: OutputKind, message: impl Into<String>) -> Self {
    Self {
      kind,
      message: message.into(),
    }
  }

  /// Renders `message` into an owned record.
  pub fn render(kind: OutputKind, message: &dyn Display) -> Self {
    Self::new(kind, message.to_string())
  }

  pub const fn get_channel(&self) -> OutputKind {
    self.kind
  }

  pub fn get_message(&self) -> &str {
    &self.message
  }
}

#[cfg(test)]
mod tests {
  use super::OutputRecord;
  use crate::output_kind::OutputKind;

  #[test]
  fn renders_a_message_into_an_owned_record() {
    let record: OutputRecord = OutputRecord::render(OutputKind::Error, &format_args!("Mesh {} is not valid", 3));

    assert_eq!(record.get_channel(), OutputKind::Error);
    assert_eq!(record.get_message(), "Mesh 3 is not valid");
  }
}
