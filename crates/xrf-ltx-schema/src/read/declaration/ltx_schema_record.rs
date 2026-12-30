use std::ops::Bound;

use xrf_collections::BTreeMap;
use xrf_ltx::{LtxValue, LtxValueField};

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::keyword::ltx_schema_keyword_place::LtxSchemaKeywordPlace;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::read::declaration::ltx_schema_declaration::LtxSchemaDeclaration;
use crate::rules::ltx_schema_rules::LtxSchemaRules;
use crate::value::ltx_schema_bounds::LtxSchemaBounds;
use crate::value::ltx_schema_tuple_item::LtxSchemaTupleItem;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Record in braces that describes a type: `{ type = f32, minimum = 0 }`.
///
/// Every error is phrased with the field as its subject.
pub(crate) struct LtxSchemaRecord<'a> {
  fields: BTreeMap<LtxSchemaKeyword, &'a LtxValue>,
}

impl<'a> LtxSchemaRecord<'a> {
  /// Reads the keywords of a record's `fields`.
  pub(crate) fn read(fields: &'a [LtxValueField]) -> Result<Self, String> {
    let mut held: BTreeMap<LtxSchemaKeyword, &LtxValue> = BTreeMap::new();

    for LtxValueField { name, value } in fields {
      let keyword: LtxSchemaKeyword =
        LtxSchemaKeyword::find(LtxSchemaKeywordPlace::Record, name).map_err(|message| {
          if LtxSchemaKeyword::find(LtxSchemaKeywordPlace::Field, name).is_ok() {
            format!("'{name}' stands on a line of its own below the field, not in braces")
          } else {
            message
          }
        })?;

      if held.insert(keyword, value).is_some() {
        return Err(format!("'{name}' is written twice"));
      }
    }

    Ok(Self { fields: held })
  }

  /// Reads the type that the record describes.
  pub(crate) fn read_type(&self) -> Result<LtxSchemaType, String> {
    let shapes: Vec<LtxSchemaKeyword> = LtxSchemaKeyword::SHAPES
      .into_iter()
      .filter(|keyword| self.fields.contains_key(keyword))
      .collect();
    let [shape] = shapes.as_slice() else {
      let names = |keywords: &[LtxSchemaKeyword]| keywords.iter().map(|it| it.as_name()).collect::<Vec<&str>>();

      return Err(if shapes.is_empty() {
        format!(
          "says no type: write one of {}",
          names(&LtxSchemaKeyword::SHAPES).join(", ")
        )
      } else {
        format!("says '{}' at once: write one", names(&shapes).join("' and '"))
      });
    };

    if *shape == LtxSchemaKeyword::Type && self.fields.len() == 1 {
      return Err(format!(
        "says a name alone: write '{}' without the braces",
        self.fields[shape]
      ));
    }

    let mut value: LtxSchemaType = self.read_shape(*shape)?;

    self.check_companions(*shape)?;
    self.apply_bounds(&mut value)?;

    Ok(value)
  }

  /// Reads whether the field must be written, `None` when the record does not say.
  pub(crate) fn read_presence(&self) -> Result<Option<LtxSchemaPresence>, String> {
    let is_optional: bool = match self.find_text(LtxSchemaKeyword::Optional)? {
      None => false,
      Some("true") => true,
      Some(_) => return Err(String::from("takes 'optional' as 'true', or leaves it out")),
    };

    match (is_optional, self.fields.get(&LtxSchemaKeyword::Default)) {
      (true, Some(_)) => Err(String::from("may be left out, as it has a default: drop 'optional'")),
      (true, None) => Ok(Some(LtxSchemaPresence::Optional)),
      (false, Some(default)) => Ok(Some(LtxSchemaPresence::Default(LtxValue::clone(default)))),
      (false, None) => Ok(None),
    }
  }

  fn read_shape(&self, shape: LtxSchemaKeyword) -> Result<LtxSchemaType, String> {
    let written: &LtxValue = self.fields[&shape];

    match shape {
      LtxSchemaKeyword::Enum => Self::get_list(shape, written)?
        .iter()
        .map(|word| Self::get_text(shape, word).map(String::from))
        .collect::<Result<_, String>>()
        .map(LtxSchemaType::Enum),
      LtxSchemaKeyword::AnyOf => Self::get_list(shape, written)?
        .iter()
        .map(LtxSchemaDeclaration::read_type)
        .collect::<Result<_, String>>()
        .map(LtxSchemaType::AnyOf),
      LtxSchemaKeyword::Items => Ok(LtxSchemaType::List {
        items: Box::new(LtxSchemaDeclaration::read_type(written)?),
        min_items: self.find_length(LtxSchemaKeyword::MinItems)?,
        max_items: self.find_length(LtxSchemaKeyword::MaxItems)?,
      }),
      LtxSchemaKeyword::Tuple => Self::read_tuple(Self::get_list(shape, written)?),
      LtxSchemaKeyword::Values => Ok(LtxSchemaType::Map {
        keys: self
          .fields
          .get(&LtxSchemaKeyword::Keys)
          .map(|keys| LtxSchemaDeclaration::read_type(keys))
          .transpose()?
          .map(Box::new),
        values: Box::new(LtxSchemaDeclaration::read_type(written)?),
      }),
      LtxSchemaKeyword::Reference => Self::get_text(shape, written)?
        .strip_prefix('$')
        .map(|schema| LtxSchemaType::Reference(LtxSchemaDeclaration::read_schema_name(schema)))
        .ok_or_else(|| String::from("takes 'reference' as the name of a schema, which starts with '$'")),
      _ => LtxSchemaDeclaration::read_name(Self::get_text(shape, written)?),
    }
  }

  fn read_tuple(written: &[LtxValue]) -> Result<LtxSchemaType, String> {
    written
      .iter()
      .map(|item| {
        let optional: Option<&str> = match item {
          LtxValue::Text(name) => name.strip_prefix(LtxSchemaDeclaration::OPTIONAL_MARK),
          _ => None,
        };

        Ok(LtxSchemaTupleItem {
          value: match optional {
            Some(name) => LtxSchemaDeclaration::read_name(name)?,
            None => LtxSchemaDeclaration::read_type(item)?,
          },
          is_optional: optional.is_some(),
        })
      })
      .collect::<Result<_, String>>()
      .map(LtxSchemaType::Tuple)
  }

  /// Checks that `keys`, `min_items` and `max_items` stand beside the keyword they belong to.
  fn check_companions(&self, shape: LtxSchemaKeyword) -> Result<(), String> {
    let companions: [(LtxSchemaKeyword, LtxSchemaKeyword); 3] = [
      (LtxSchemaKeyword::Keys, LtxSchemaKeyword::Values),
      (LtxSchemaKeyword::MinItems, LtxSchemaKeyword::Items),
      (LtxSchemaKeyword::MaxItems, LtxSchemaKeyword::Items),
    ];

    for (companion, owner) in companions {
      if self.fields.contains_key(&companion) && shape != owner {
        return Err(format!(
          "has '{}', which goes with '{}'",
          companion.as_name(),
          owner.as_name()
        ));
      }
    }

    Ok(())
  }

  /// Sets the bounds and the unit that the record gives to `value`, which must be a scalar to have a place for them.
  fn apply_bounds(&self, value: &mut LtxSchemaType) -> Result<(), String> {
    let written: LtxSchemaBounds = LtxSchemaBounds {
      min: self.find_end(LtxSchemaKeyword::Minimum, LtxSchemaKeyword::ExclusiveMinimum)?,
      max: self.find_end(LtxSchemaKeyword::Maximum, LtxSchemaKeyword::ExclusiveMaximum)?,
    };
    let written_unit: Option<String> = self
      .find_text(LtxSchemaKeyword::Unit)?
      .map(LtxValue::unquote_text)
      .transpose()?
      .map(String::from);

    if written == LtxSchemaBounds::UNBOUNDED && written_unit.is_none() {
      return Ok(());
    }

    match value {
      LtxSchemaType::Scalar { bounds, unit, .. } => {
        *bounds = written;
        *unit = written_unit;

        Ok(())
      }
      _ => Err(String::from(LtxSchemaRules::NO_NUMBER)),
    }
  }

  /// Returns the end of the bounds that one of two keywords gives.
  fn find_end(&self, included: LtxSchemaKeyword, excluded: LtxSchemaKeyword) -> Result<Bound<f64>, String> {
    match (self.find_number(included)?, self.find_number(excluded)?) {
      (Some(_), Some(_)) => Err(format!(
        "has both '{}' and '{}': write one",
        included.as_name(),
        excluded.as_name()
      )),
      (Some(number), None) => Ok(Bound::Included(number)),
      (None, Some(number)) => Ok(Bound::Excluded(number)),
      (None, None) => Ok(Bound::Unbounded),
    }
  }

  fn find_number(&self, keyword: LtxSchemaKeyword) -> Result<Option<f64>, String> {
    self
      .find_text(keyword)?
      .map(|text| {
        text
          .parse::<f64>()
          .ok()
          .filter(|number| number.is_finite())
          .ok_or_else(|| format!("takes '{}' as a number, not '{text}'", keyword.as_name()))
      })
      .transpose()
  }

  fn find_length(&self, keyword: LtxSchemaKeyword) -> Result<Option<usize>, String> {
    self
      .find_text(keyword)?
      .map(|text| {
        text
          .parse::<usize>()
          .map_err(|_| format!("takes '{}' as a whole number, not '{text}'", keyword.as_name()))
      })
      .transpose()
  }

  fn find_text(&self, keyword: LtxSchemaKeyword) -> Result<Option<&'a str>, String> {
    self
      .fields
      .get(&keyword)
      .map(|value| Self::get_text(keyword, value))
      .transpose()
  }

  fn get_text(keyword: LtxSchemaKeyword, value: &LtxValue) -> Result<&str, String> {
    match value {
      LtxValue::Text(text) => Ok(text),
      LtxValue::List(_) | LtxValue::Record(_) => Err(format!("takes one text in '{}'", keyword.as_name())),
    }
  }

  fn get_list(keyword: LtxSchemaKeyword, value: &LtxValue) -> Result<&[LtxValue], String> {
    match value {
      LtxValue::List(items) => Ok(items),
      LtxValue::Text(_) | LtxValue::Record(_) => {
        Err(format!("takes a list in square brackets in '{}'", keyword.as_name()))
      }
    }
  }
}
