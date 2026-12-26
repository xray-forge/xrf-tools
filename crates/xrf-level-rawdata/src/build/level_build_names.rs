use std::borrow::Cow;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

/// Name table of a build: each name once, in the order first named and with the spelling it first had.
///
/// As in the editor, shaders are told apart exactly and textures without ASCII case.
pub(crate) struct LevelBuildNames {
  names: Vec<String>,
  indexes: HashMap<String, u16>,
  is_case_blind: bool,
}

impl LevelBuildNames {
  /// `u16(-1)`, which a material's compiler shader uses for none, so no table gives it out.
  pub(crate) const NO_INDEX: u16 = u16::MAX;

  /// Creates a table that tells names apart exactly.
  pub(crate) fn exact() -> Self {
    Self::new(false)
  }

  /// Creates a table that tells names apart without ASCII case.
  pub(crate) fn case_blind() -> Self {
    Self::new(true)
  }

  fn new(is_case_blind: bool) -> Self {
    Self {
      names: Vec::new(),
      indexes: HashMap::new(),
      is_case_blind,
    }
  }

  /// Returns the index of `name`, adding it when new.
  ///
  /// # Errors
  ///
  /// Returns an error when the table would outgrow its `u16` indices.
  pub(crate) fn intern(&mut self, name: &str) -> XrfResult<u16> {
    // Most names repeat, so one with nothing to fold is looked up without a copy.
    let key: Cow<'_, str> = if self.is_case_blind && name.bytes().any(|byte| byte.is_ascii_uppercase()) {
      Cow::Owned(name.to_ascii_lowercase())
    } else {
      Cow::Borrowed(name)
    };

    if let Some(index) = self.indexes.get(key.as_ref()) {
      return Ok(*index);
    }

    let index: u16 = Self::get_index(self.names.len())?;

    self.names.push(name.to_owned());
    self.indexes.insert(key.into_owned(), index);

    Ok(index)
  }

  /// Returns the names in the order first named.
  pub(crate) fn get_names(&self) -> &[String] {
    &self.names
  }

  /// Converts `index` to a table index.
  ///
  /// # Errors
  ///
  /// Returns an error when `index` reaches [`Self::NO_INDEX`].
  pub(crate) fn get_index(index: usize) -> XrfResult<u16> {
    u16::try_from(index)
      .ok()
      .filter(|index| *index != Self::NO_INDEX)
      .ok_or_else(|| XrfError::invalid("A build's table holds more entries than its u16 indices number"))
  }
}
