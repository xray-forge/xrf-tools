use xrf_game_definition::{DefinitionValue, DefinitionValueType};
use xrf_game_expression::{ExpressionObject, ExpressionRead, ExpressionScope, ExpressionSource, ExpressionType};

/// Value given to a fact, to a field of an event or to a parameter of a quest, as a definition writes it. The
/// declaration of what it is given to tells its type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclaredValue {
  /// Text without quotes.
  pub(crate) text: String,
  pub(crate) is_quoted: bool,
  /// Value that the text reads as the action runs, if it says where from. `actor` is not among them: it may also be the
  /// name of a definition.
  pub(crate) read: Option<ExpressionRead>,
  /// Kind of the definition that `read` names, if it names one.
  pub(crate) kind: Option<String>,
  /// Object that the text names where an object stands.
  pub(crate) object: Option<ExpressionObject>,
}

impl DeclaredValue {
  /// Text that stands for no object.
  pub(crate) const NONE: &'static str = "none";

  /// Returns whether it is written as none.
  pub(crate) fn is_none(&self) -> bool {
    !self.is_quoted && self.text == Self::NONE
  }

  /// Returns the reason it is no value of the type `kind` in `scope`, if it is none. What a definition is named is not
  /// checked.
  pub(crate) fn find_problem(&self, kind: ExpressionType, scope: ExpressionScope<'_>) -> Option<String> {
    if let Some(read) = &self.read {
      let given: ExpressionType = read.get_type();
      let is_taken: bool = given == kind || (given == ExpressionType::Integer && kind == ExpressionType::Number);

      return (!is_taken).then(|| {
        format!(
          "'{}' is of the type '{}', not '{}'",
          self.text,
          given.get_name(),
          kind.get_name()
        )
      });
    }

    match kind {
      ExpressionType::Object if self.is_quoted => {
        Some(format!("'\"{}\"' is a text, and an object stands here", self.text))
      }
      ExpressionType::Object => ExpressionObject::read(&self.text, scope).err(),
      ExpressionType::Number => f32::parse(&self.text).err(),
      ExpressionType::Integer => i32::parse(&self.text).err(),
      ExpressionType::Boolean => bool::parse(&self.text).err(),
      // A command gives one word, which its line quotes by itself.
      ExpressionType::Text if !self.is_quoted && scope.objects.is_none() => Some(format!(
        "'{0}' is a name, and a text stands here: write '\"{0}\"'",
        self.text
      )),
      ExpressionType::Text | ExpressionType::Definition => None,
    }
  }
}

impl DefinitionValue for DeclaredValue {
  const KEEPS_READS: bool = true;

  fn describe() -> DefinitionValueType {
    DefinitionValueType::Text
  }

  fn parse(text: &str) -> Result<Self, String> {
    Self::parse_in(text, None)
  }

  fn parse_in(written: &str, scope: Option<ExpressionScope<'_>>) -> Result<Self, String> {
    let is_quoted: bool = written.starts_with('"');
    let text: String = String::parse(written)?;
    let read: Option<ExpressionRead> = scope
      .filter(|_| !is_quoted && ExpressionSource::split(&text).is_some())
      .map(|scope| ExpressionRead::read(&text, scope))
      .transpose()?;
    let kind: Option<String> = read
      .as_ref()
      .zip(scope)
      .and_then(|(read, scope)| read.find_kind(scope))
      .map(String::from);
    let object: Option<ExpressionObject> = match &read {
      Some(read) => read.get_object().cloned(),
      None => scope
        .filter(|_| !is_quoted)
        .and_then(|scope| ExpressionObject::read(&text, scope).ok()),
    };

    Ok(Self {
      text,
      is_quoted,
      read,
      kind,
      object,
    })
  }
}
