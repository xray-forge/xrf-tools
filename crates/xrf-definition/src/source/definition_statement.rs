use xrf_ltx::{LtxValue, LtxValueField};

use crate::call::definition_call_place::DefinitionCallPlace;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::source::definition_operation::DefinitionOperation;

/// Field line of a definition file.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionStatement {
  /// Field's whole path inside its definition, including the header's part: `fire.rate`.
  pub(crate) path: String,
  pub(crate) operation: DefinitionOperation,
  /// Value as written; an empty text when the operation takes none. A record only for
  /// [`DefinitionOperation::AppendRecord`].
  pub(crate) value: LtxValue,
  pub(crate) location: DefinitionLocation,
}

impl DefinitionStatement {
  /// Returns what the line does with the records that its calls stand for, at the `places` where a definition of its
  /// kind may hold them. One that adds several calls is a statement for each.
  ///
  /// # Errors
  ///
  /// Returns the reason a call does not read, phrased with the field as its subject.
  pub(crate) fn read_calls(self, places: &[DefinitionCallPlace]) -> Result<Vec<Self>, String> {
    if places.is_empty() || self.value == LtxValue::Text(String::new()) {
      return Ok(vec![self]);
    }

    let is_adding: bool = self.operation == DefinitionOperation::Append
      && !matches!(self.value, LtxValue::Record(_))
      && places.iter().any(|place| place.is_list && place.is_at(&self.path));
    let value: LtxValue = match self.value {
      // A record is added to a list whole, under a number that is not known yet.
      value @ LtxValue::Record(_) if self.operation == DefinitionOperation::Append => {
        Self::read_value_calls(&format!("{}.1", self.path), value, places)?
      }
      value => Self::read_value_calls(&self.path, value, places)?,
    };

    Ok(match value {
      // Each is numbered after the last, whatever numbers it has among these.
      LtxValue::Record(calls) if is_adding => calls
        .into_iter()
        .map(|LtxValueField { value, .. }| Self {
          path: self.path.clone(),
          operation: self.operation,
          value,
          location: self.location.clone(),
        })
        .collect(),
      value => vec![Self { value, ..self }],
    })
  }

  /// Returns `value`, written at `path`, with each call in it as the record it stands for.
  fn read_value_calls(path: &str, value: LtxValue, places: &[DefinitionCallPlace]) -> Result<LtxValue, String> {
    if let LtxValue::Record(fields) = value {
      return fields
        .into_iter()
        .map(|LtxValueField { name, value }| {
          Ok(LtxValueField {
            value: Self::read_value_calls(&format!("{path}.{name}"), value, places)?,
            name,
          })
        })
        .collect::<Result<_, String>>()
        .map(LtxValue::Record);
    }

    let Some(DefinitionCallPlace { is_list, calls, .. }) = places.iter().find(|place| place.is_at(path)) else {
      return Ok(value);
    };
    let records: Vec<LtxValue> = calls.read_all(&value)?;

    if *is_list {
      let numbered = records.into_iter().enumerate().map(|(index, value)| LtxValueField {
        name: (index + 1).to_string(),
        value,
      });

      Ok(LtxValue::Record(numbered.collect()))
    } else {
      <[LtxValue; 1]>::try_from(records)
        .map(|[record]| record)
        .map_err(|records| format!("holds {} calls, and takes one", records.len()))
    }
  }

  /// Returns what the line does, one field at a time: `fire = { rate = 2 }` is `fire.rate = 2` from here on, which in a
  /// patch, `is_patch`, first clears `fire`.
  ///
  /// # Errors
  ///
  /// Returns the reason its record is refused, phrased with the field as its subject.
  pub(crate) fn split(self, is_patch: bool) -> Result<Vec<Self>, String> {
    let LtxValue::Record(fields) = &self.value else {
      return Ok(vec![self]);
    };

    // An added record is split only once its number is known, and its names are checked at its line.
    let number: usize = usize::from(self.operation == DefinitionOperation::Append);

    Self::check_names(fields, DefinitionKey::count_names(&self.path) + number)?;

    match self.operation {
      DefinitionOperation::Append => Ok(vec![Self {
        operation: DefinitionOperation::AppendRecord,
        ..self
      }]),
      DefinitionOperation::Set if is_patch => {
        let cleared: Self = Self {
          path: self.path.clone(),
          operation: DefinitionOperation::Replace,
          value: LtxValue::Text(String::new()),
          location: self.location.clone(),
        };

        Ok(std::iter::once(cleared).chain(self.into_fields()).collect())
      }
      DefinitionOperation::Remove => Err(format!(
        "removes a whole record, which '<' does not do: unset it by its number, as '!{}.1'",
        self.path
      )),
      _ => Ok(self.into_fields()),
    }
  }

  /// Splits its record into a statement that sets each field there, at any depth.
  pub(crate) fn into_fields(self) -> Vec<Self> {
    let mut statements: Vec<Self> = Vec::new();

    Self::collect_fields(self.path, self.value, &self.location, &mut statements);

    statements
  }

  /// Adds to `statements` those that set `value`, written at `location`, or each field of a record, under `path`.
  fn collect_fields(path: String, value: LtxValue, location: &DefinitionLocation, statements: &mut Vec<Self>) {
    if let LtxValue::Record(fields) = value {
      for LtxValueField { name, value } in fields {
        Self::collect_fields(format!("{path}.{name}"), value, location, statements);
      }
    } else {
      statements.push(Self {
        path,
        operation: DefinitionOperation::Set,
        value,
        location: location.clone(),
      });
    }
  }

  /// Checks the name of each of `fields`, those of the records inside them among them, under a path of `depth` names.
  fn check_names(fields: &[LtxValueField], depth: usize) -> Result<(), String> {
    fields.iter().try_for_each(|LtxValueField { name, value }| {
      let depth: usize = depth + DefinitionKey::count_names(name);

      DefinitionKey::check_path(name)?;
      DefinitionKey::check_depth(depth)?;

      match value {
        LtxValue::Record(fields) => Self::check_names(fields, depth),
        LtxValue::Text(_) | LtxValue::List(_) => Ok(()),
      }
    })
  }
}
