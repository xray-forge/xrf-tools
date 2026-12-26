use crate::access::setting_refusal::SettingRefusal;
use crate::access::setting_value::SettingValue;

/// Type of one setting's value, converted to and from [`SettingValue`]: a flag, a number, a list or a choice.
///
/// The `SettingSchema` derive implements it for a unit enum. An `Option` of one is `None` while unset; a group is not
/// one value, so it is never optional.
pub trait SettingScalar: Sized {
  /// Returns the value, or `None` while an optional one is unset.
  fn to_setting_value(&self) -> Option<SettingValue>;

  /// Converts from a setting value; `None` unsets an optional one.
  ///
  /// # Errors
  ///
  /// Returns an error when this type does not take `value`.
  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal>;
}

impl SettingScalar for bool {
  fn to_setting_value(&self) -> Option<SettingValue> {
    Some(SettingValue::Flag(*self))
  }

  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    match value {
      Some(SettingValue::Flag(is_on)) => Ok(is_on),
      Some(_) => Err(SettingRefusal::Kind { expected: "a flag" }),
      None => Err(SettingRefusal::NotOptional),
    }
  }
}

/// A supplied choice, kept as its word, such as a key's name.
impl SettingScalar for String {
  fn to_setting_value(&self) -> Option<SettingValue> {
    Some(SettingValue::Choice(self.clone()))
  }

  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    match value {
      Some(SettingValue::Choice(word)) => Ok(word),
      Some(_) => Err(SettingRefusal::Kind { expected: "a choice" }),
      None => Err(SettingRefusal::NotOptional),
    }
  }
}

impl SettingScalar for f32 {
  fn to_setting_value(&self) -> Option<SettingValue> {
    Some(SettingValue::Fraction(*self))
  }

  /// Takes a fraction, or a whole number as the nearest fraction.
  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    match value {
      Some(SettingValue::Fraction(value)) => Ok(value),
      Some(SettingValue::Whole(value)) => Ok(value as Self),
      Some(_) => Err(SettingRefusal::Kind { expected: "a number" }),
      None => Err(SettingRefusal::NotOptional),
    }
  }
}

impl SettingScalar for u32 {
  fn to_setting_value(&self) -> Option<SettingValue> {
    Some(SettingValue::Whole(i64::from(*self)))
  }

  /// Takes a whole number in range, or a fraction with nothing after its point.
  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    let whole: i64 = match value {
      Some(SettingValue::Whole(value)) => value,
      Some(SettingValue::Fraction(value)) if value.fract() != 0.0 || !value.is_finite() => {
        return Err(SettingRefusal::NotWhole { value });
      }
      Some(SettingValue::Fraction(value)) => value as i64,
      Some(_) => {
        return Err(SettingRefusal::Kind {
          expected: "a whole number",
        });
      }
      None => return Err(SettingRefusal::NotOptional),
    };

    Self::try_from(whole).map_err(|_| SettingRefusal::Range { value: whole })
  }
}

impl SettingScalar for Vec<f32> {
  fn to_setting_value(&self) -> Option<SettingValue> {
    Some(SettingValue::List(self.clone()))
  }

  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    match value {
      Some(SettingValue::List(values)) => Ok(values),
      Some(_) => Err(SettingRefusal::Kind { expected: "a list" }),
      None => Err(SettingRefusal::NotOptional),
    }
  }
}

impl<const LENGTH: usize> SettingScalar for [f32; LENGTH] {
  fn to_setting_value(&self) -> Option<SettingValue> {
    Some(SettingValue::List(self.to_vec()))
  }

  /// Takes a list of exactly the array's length.
  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    let values: Vec<f32> = Vec::from_setting_value(value)?;
    let given: usize = values.len();

    values
      .try_into()
      .map_err(|_| SettingRefusal::Length { length: LENGTH, given })
  }
}

impl<T: SettingScalar> SettingScalar for Option<T> {
  fn to_setting_value(&self) -> Option<SettingValue> {
    self.as_ref().and_then(T::to_setting_value)
  }

  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    value.map(|value| T::from_setting_value(Some(value))).transpose()
  }
}
