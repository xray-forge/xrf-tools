use xrf_ltx::LtxValue;

use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::rules::ltx_schema_rules::LtxSchemaRules;
use crate::value::ltx_schema_bounds::LtxSchemaBounds;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_type::LtxSchemaType;

impl LtxSchemaRules<'_> {
  /// Checks that each type in `value` has values, and stands where they can be written.
  ///
  /// # Errors
  ///
  /// Returns the first reason it cannot be used.
  pub(crate) fn check_type(&self, value: &LtxSchemaType) -> Result<(), String> {
    for inner in value.list_inner() {
      self.check_type(inner)?;
    }

    match value {
      LtxSchemaType::Schema(_) | LtxSchemaType::Reference(_) => Ok(()),
      LtxSchemaType::Scalar { scalar, bounds, unit } => {
        if *bounds == LtxSchemaBounds::UNBOUNDED && unit.is_none() {
          Ok(())
        } else if !scalar.is_number() {
          Err(String::from(Self::NO_NUMBER))
        } else if !bounds.is_finite() {
          Err(String::from("has a bound that is no number"))
        } else if bounds.is_empty_for(*scalar) {
          Err(format!("has bounds that hold no {}", scalar.as_name()))
        } else {
          Ok(())
        }
      }
      LtxSchemaType::Enum(words) => Self::check_enum(words),
      LtxSchemaType::AnyOf(types) => {
        if types.is_empty() {
          Err(String::from("takes any of several types, and lists none"))
        } else if !types.iter().all(|value| self.is_text(value)) {
          Err(String::from("takes any of several types, each of which is one text"))
        } else if self
          .schemas
          .list_alternatives(value)
          .into_iter()
          .filter(|value| Self::is_name(value))
          .count()
          > 1
        {
          // One name could then be looked up in two places.
          Err(String::from("takes any of several types, of which one alone is a name"))
        } else {
          Ok(())
        }
      }
      LtxSchemaType::List {
        items,
        min_items,
        max_items,
      } => {
        if !self.is_item(items) && !self.is_part(items) {
          Err(String::from(
            "is a list, whose items are each one text without commas, or a part",
          ))
        } else if max_items.is_some_and(|greatest| min_items.is_some_and(|least| least > greatest)) {
          Err(String::from("takes a list of no length"))
        } else {
          Ok(())
        }
      }
      LtxSchemaType::Tuple(items) => {
        if items.is_empty() {
          Err(String::from("is a tuple, and lists no value"))
        } else if items.windows(2).any(|pair| pair[0].is_optional && !pair[1].is_optional) {
          Err(String::from(
            "has an optional value in its tuple with a required one after it",
          ))
        } else if items
          .iter()
          .any(|item| item.is_optional && item.value.find_name().is_none())
        {
          Err(String::from(
            "has an optional value in its tuple that is no name: name its type with '@value'",
          ))
        } else if items.iter().all(|item| self.is_item(&item.value)) {
          Ok(())
        } else {
          Err(String::from(
            "is a tuple, whose values are each one text without commas",
          ))
        }
      }
      LtxSchemaType::Map { keys, values } => {
        if keys.as_ref().is_some_and(|keys| !self.is_item(keys)) {
          Err(String::from("is a map, whose names are each one text without commas"))
        } else if !self.is_part(values) && !self.is_line(values) {
          Err(String::from(
            "is a map, whose values are each a part or stand on one line",
          ))
        } else {
          Ok(())
        }
      }
    }
  }

  /// Checks the `words` of an `enum`.
  pub(crate) fn check_enum(words: &[String]) -> Result<(), String> {
    if words.is_empty() {
      return Err(String::from("lists no word"));
    }

    for (index, word) in words.iter().enumerate() {
      if word.contains('"') || !Self::is_read_back(&LtxValue::Text(word.clone())) {
        return Err(format!("lists '{word}', and a word neither has quotes nor needs them"));
      }

      if words[..index].contains(word) {
        return Err(format!("lists the word '{word}' twice"));
      }
    }

    Ok(())
  }

  /// Returns whether `value`, written inside a list or a record, reads as itself.
  fn is_read_back(value: &LtxValue) -> bool {
    matches!(
      LtxValue::parse(&format!("[{value}]")),
      Ok(LtxValue::List(items)) if items.as_slice() == std::slice::from_ref(value)
    )
  }

  /// Checks that the field's default is a value of the field.
  pub(crate) fn check_default(&self, field: &LtxSchemaField) -> Result<(), String> {
    let LtxSchemaPresence::Default(default) = &field.presence else {
      return Ok(());
    };

    if !self.is_line(&field.value) {
      return Err(String::from(
        "has a default, which goes with a value and not with fields",
      ));
    }

    if !Self::is_read_back(default) {
      return Err(format!("has the default '{default}', which takes quotes"));
    }

    let value: &LtxSchemaType = self.schemas.resolve(&field.value);
    let texts: Vec<String> = match default {
      LtxValue::Text(text) => vec![text.clone()],
      LtxValue::List(_) if *value == LtxSchemaType::ANY => return Ok(()),
      LtxValue::List(items) => {
        let texts: Vec<String> = items
          .iter()
          .map(|item| match item {
            LtxValue::Text(text) => Some(text.clone()),
            LtxValue::List(_) | LtxValue::Record(_) => None,
          })
          .collect::<Option<_>>()
          .ok_or_else(|| String::from("has a default whose items are not each one text"))?;

        if matches!(value, LtxSchemaType::List { .. } | LtxSchemaType::Tuple(_)) {
          texts
        } else if self.schemas.is_split(value) {
          vec![texts.join(", ")]
        } else {
          return Err(String::from("has a list as its default, and takes one value"));
        }
      }
      LtxValue::Record(_) => return Err(String::from("has a record as its default, and takes a value")),
    };

    self
      .schemas
      .check_texts(&field.value, &texts)
      .into_iter()
      .collect::<Result<Vec<_>, String>>()
      .map(drop)
      .map_err(|message| format!("its default {message}"))
  }

  /// Returns whether a `value` is one text. A name of no schema passes, since it is reported itself.
  fn is_text(&self, value: &LtxSchemaType) -> bool {
    match self.schemas.resolve(value) {
      LtxSchemaType::Scalar { .. } | LtxSchemaType::Enum(_) | LtxSchemaType::Reference(_) | LtxSchemaType::AnyOf(_) => {
        true
      }
      LtxSchemaType::Schema(name) => self.schemas.get(name).is_none(),
      LtxSchemaType::List { .. } | LtxSchemaType::Tuple(_) | LtxSchemaType::Map { .. } => false,
    }
  }

  /// Returns whether a `value` is one text that a comma may follow.
  fn is_item(&self, value: &LtxSchemaType) -> bool {
    self.is_text(value) && !self.schemas.is_split(value)
  }

  /// Returns whether a `value` is written on one line.
  fn is_line(&self, value: &LtxSchemaType) -> bool {
    match self.schemas.resolve(value) {
      LtxSchemaType::List { items, .. } => !self.is_part(items),
      LtxSchemaType::Tuple(_) => true,
      value => self.is_text(value),
    }
  }

  fn is_part(&self, value: &LtxSchemaType) -> bool {
    matches!(self.schemas.resolve(value), LtxSchemaType::Schema(_))
  }

  /// Returns whether a `value`, which is no union, names something that is looked up.
  fn is_name(value: &LtxSchemaType) -> bool {
    matches!(
      value,
      LtxSchemaType::Reference(_)
        | LtxSchemaType::Scalar {
          scalar: LtxSchemaScalar::Section,
          ..
        }
    )
  }
}
