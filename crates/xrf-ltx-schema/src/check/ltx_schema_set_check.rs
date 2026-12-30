use xrf_text::EditDistance;

use crate::check::ltx_schema_match::LtxSchemaMatch;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::value::ltx_schema_bounds::LtxSchemaBounds;
use crate::value::ltx_schema_enum_value::LtxSchemaEnumValue;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_type::LtxSchemaType;

impl LtxSchemaSet {
  /// Checks that `text` is a `value`, which is one text: no list, no part and no map.
  ///
  /// # Errors
  ///
  /// Returns the reason it is not, phrased with the field as its subject.
  pub fn check_text<'a>(&'a self, value: &'a LtxSchemaType, text: &'a str) -> Result<LtxSchemaMatch<'a>, String> {
    match self.resolve(value) {
      LtxSchemaType::Scalar { scalar, bounds, unit } => {
        scalar.check_text(text)?;
        Self::check_bounds(*scalar, bounds, unit.as_deref(), text)?;

        Ok(match scalar {
          LtxSchemaScalar::Section => LtxSchemaMatch::Section { name: text },
          LtxSchemaScalar::Condition | LtxSchemaScalar::EntityExpression => LtxSchemaMatch::Unchecked,
          _ => LtxSchemaMatch::Checked,
        })
      }
      LtxSchemaType::Enum(values) => Self::check_enum(values, text),
      union @ LtxSchemaType::AnyOf(_) => self.check_any_of(union, text),
      LtxSchemaType::Reference(schema) if text.is_empty() => {
        Err(format!("names no {}", self.get_kind(schema).unwrap_or(schema)))
      }
      LtxSchemaType::Reference(schema) => Ok(LtxSchemaMatch::Reference { schema, name: text }),
      LtxSchemaType::Schema(_) => Err(String::from("holds fields of its own, not a value")),
      LtxSchemaType::List { .. } | LtxSchemaType::Tuple(_) => Err(String::from("holds a list, not one value")),
      LtxSchemaType::Map { .. } => Err(String::from("holds values, each under a name of its own, not one")),
    }
  }

  /// Checks that `texts` are the values of a list or a tuple of the type `value`. Returns the result for each text, and
  /// a last one when there are too few or too many.
  ///
  /// A tuple with a wrong number of values has only that result, since each text could stand at another place.
  pub fn check_texts<'a>(
    &'a self,
    value: &'a LtxSchemaType,
    texts: &'a [String],
  ) -> Vec<Result<LtxSchemaMatch<'a>, String>> {
    match self.resolve(value) {
      LtxSchemaType::List {
        items,
        min_items,
        max_items,
      } => texts
        .iter()
        .map(|text| self.check_text(items, text))
        .chain(Self::check_count(texts.len(), *min_items, *max_items).err().map(Err))
        .collect(),
      LtxSchemaType::Tuple(items) => {
        let least: usize = items.iter().filter(|item| !item.is_optional).count();

        if !(least..=items.len()).contains(&texts.len()) {
          let takes: String = if least == items.len() {
            least.to_string()
          } else {
            format!("{least} to {}", items.len())
          };

          return vec![Err(format!("holds {} values, and takes {takes}", texts.len()))];
        }

        items
          .iter()
          .zip(texts)
          .map(|(item, text)| self.check_text(&item.value, text))
          .collect()
      }
      value => texts.iter().map(|text| self.check_text(value, text)).collect(),
    }
  }

  /// Checks that a list may hold `count` items.
  ///
  /// # Errors
  ///
  /// Returns the length it takes, phrased with the field as its subject.
  pub fn check_count(count: usize, min_items: Option<usize>, max_items: Option<usize>) -> Result<(), String> {
    if let Some(least) = min_items.filter(|least| count < *least) {
      return Err(format!("holds {count}, and takes at least {least}"));
    }

    if let Some(greatest) = max_items.filter(|greatest| count > *greatest) {
      return Err(format!("holds {count}, and takes at most {greatest}"));
    }

    Ok(())
  }

  fn check_enum<'a>(values: &[LtxSchemaEnumValue], text: &str) -> Result<LtxSchemaMatch<'a>, String> {
    let names = || values.iter().map(|value| value.name.as_str());

    if names().any(|name| name == text) {
      return Ok(LtxSchemaMatch::Checked);
    }

    Err(match EditDistance::find_closest(text, names()) {
      Some(closest) => format!("'{text}' is no choice; did you mean '{closest}'?"),
      None => format!("'{text}' is none of {}", names().collect::<Vec<&str>>().join(", ")),
    })
  }

  /// Checks `text` against each type of `union`. One that takes it with nothing left to look up wins over one that does
  /// not, so a word such as `none` beside a section's name is no name.
  fn check_any_of<'a>(&'a self, union: &'a LtxSchemaType, text: &'a str) -> Result<LtxSchemaMatch<'a>, String> {
    let types: Vec<&LtxSchemaType> = self.list_alternatives(union);

    types
      .iter()
      .filter_map(|value| self.check_text(value, text).ok())
      .min_by_key(|found| match found {
        LtxSchemaMatch::Checked => 0,
        LtxSchemaMatch::Reference { .. } | LtxSchemaMatch::Section { .. } => 1,
        LtxSchemaMatch::Unchecked => 2,
      })
      .ok_or_else(|| {
        let mut names: Vec<String> = Vec::new();

        for name in types.iter().map(ToString::to_string) {
          if !names.contains(&name) {
            names.push(name);
          }
        }

        format!("'{text}' is none of these: {}", names.join("; "))
      })
  }

  /// Checks that each number of `text` is within `bounds` as written and as stored: a number too small for an `f32` is
  /// stored as 0.
  fn check_bounds(
    scalar: LtxSchemaScalar,
    bounds: &LtxSchemaBounds,
    unit: Option<&str>,
    text: &str,
  ) -> Result<(), String> {
    if *bounds == LtxSchemaBounds::UNBOUNDED {
      return Ok(());
    }

    let refuse = |stored: String| -> Result<(), String> {
      let unit: String = unit.map(|unit| format!(" {unit}")).unwrap_or_default();

      Err(format!("is {text}{stored}, and takes a number {bounds}{unit}"))
    };

    for number in text.split(',').map(str::trim) {
      if !number.parse().is_ok_and(|number| bounds.contains(number)) {
        return refuse(String::new());
      }

      if let Ok(stored) = number.parse::<f32>()
        && !scalar.is_whole()
        && !bounds.contains_stored(stored)
      {
        return refuse(format!(", which is stored as {stored}"));
      }
    }

    Ok(())
  }
}
