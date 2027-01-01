use xrf_collections::BTreeMap;
use xrf_ltx::{LtxValue, LtxValueField};
use xrf_text::EditDistance;

use crate::call::definition_call_signature::DefinitionCallSignature;
use crate::source::definition_syntax::DefinitionSyntax;

/// Calls that stand for records of one schema: the word of a call is the value of one field, which picks the others.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionCalls {
  field: String,
  signatures: BTreeMap<String, DefinitionCallSignature>,
  /// Whether a word may be missing here, or its parameters, since a line of the schema was lost.
  is_open: bool,
}

impl DefinitionCalls {
  /// Creates the calls whose word is the value of `field`, each with its signature.
  pub fn new<'a>(field: &str, signatures: impl IntoIterator<Item = (&'a str, DefinitionCallSignature)>) -> Self {
    Self {
      field: String::from(field),
      signatures: signatures
        .into_iter()
        .map(|(word, signature)| (String::from(word), signature))
        .collect(),
      is_open: false,
    }
  }

  /// Lets a call of any other word through, with the values that have a name: what it takes is unknown.
  #[must_use]
  pub(crate) fn into_open(self) -> Self {
    Self { is_open: true, ..self }
  }

  /// Writes the record of `fields`, by path, as the call it can be written as. Returns `None` when its word is not
  /// written, or is none of these.
  pub fn write<'f>(&self, fields: impl IntoIterator<Item = (&'f str, &'f LtxValue)>) -> Option<String> {
    let mut fields: Vec<(&str, &LtxValue)> = fields.into_iter().collect();
    let word: usize = fields.iter().position(|(path, _)| *path == self.field)?;
    let word: String = fields.remove(word).1.to_string();

    Some(self.signatures.get(&word)?.write(&word, &fields))
  }

  /// Describes the call of `word` for a person, by the names of its parameters. Returns `None` when it is none of these.
  pub fn describe(&self, word: &str) -> Option<String> {
    Some(self.signatures.get(word)?.describe(word))
  }

  /// Returns the record that each call of `value` stands for, in order.
  ///
  /// # Errors
  ///
  /// Returns the reason one does not read, phrased with the field that holds them as its subject.
  pub(crate) fn read_all(&self, value: &LtxValue) -> Result<Vec<LtxValue>, String> {
    let calls = DefinitionSyntax::split_items(value)?;

    calls.iter().map(|call| self.read(call)).collect()
  }

  /// Returns the record that `call` stands for.
  fn read(&self, call: &LtxValue) -> Result<LtxValue, String> {
    let (word, arguments) = match call {
      LtxValue::Text(text) => text
        .strip_suffix(')')
        .and_then(|text| text.split_once('('))
        .ok_or_else(|| self.describe_uncalled(text))?,
      call => return Err(format!("holds '{call}' in place of a call, such as 'name(value)'")),
    };
    let word: &str = word.trim_end();
    let arguments: LtxValue = LtxValue::Text(String::from(arguments));
    let mut fields: Vec<LtxValueField> = vec![LtxValueField {
      name: self.field.clone(),
      value: LtxValue::Text(String::from(word)),
    }];

    let arguments = DefinitionSyntax::split_items(&arguments)?;

    match self.signatures.get(word) {
      Some(signature) => fields.extend(signature.read(word, &arguments)?),
      None if self.is_open => fields.extend(DefinitionCallSignature::list_named(&arguments)),
      None => {
        return Err(format!(
          "calls '{word}', which is no {}{}",
          self.field,
          self.suggest(word)
        ));
      }
    }

    Ok(LtxValue::Record(fields))
  }

  /// Returns the reason that `text` without parentheses is refused.
  fn describe_uncalled(&self, text: &str) -> String {
    if self.signatures.contains_key(text) {
      format!("names '{text}' without calling it: write '{text}(…)'")
    } else {
      format!("holds '{text}' in place of a call, such as 'name(value)'")
    }
  }

  fn suggest(&self, word: &str) -> String {
    EditDistance::find_closest(word, self.signatures.keys().map(String::as_str))
      .map(|closest| format!("; did you mean '{closest}'?"))
      .unwrap_or_default()
  }
}
