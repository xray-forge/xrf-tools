use std::sync::Arc;

use crate::names::expression_type::ExpressionType;

/// Value that something is started with, such as a quest, and reads by its name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpressionParameter {
  /// What reads it, `param.price`, by which it stands among the fields of an evaluation.
  pub text: Arc<str>,
  pub r#type: ExpressionType,
  /// Kind of the definitions it names, if it names any.
  pub kind: Option<String>,
  /// Whether it may be none.
  pub is_optional: bool,
}

impl ExpressionParameter {
  const PREFIX: &'static str = "param.";

  /// Returns what reads the parameter `name`.
  pub fn write_text(name: &str) -> String {
    format!("{}{name}", Self::PREFIX)
  }

  /// Returns the name that `text` reads, if it reads a parameter.
  pub fn find_name(text: &str) -> Option<&str> {
    text.strip_prefix(Self::PREFIX)
  }

  pub fn get_name(&self) -> &str {
    Self::find_name(&self.text).unwrap_or(&self.text)
  }

  /// Returns its type as a definition writes it: `?object`, `definition(entity)`.
  pub fn describe_type(&self) -> String {
    let optional: &str = if self.is_optional { "?" } else { "" };

    match &self.kind {
      Some(kind) => format!("{optional}definition({kind})"),
      None => format!("{optional}{}", self.r#type.get_name()),
    }
  }
}
