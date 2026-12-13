use std::fmt::{self, Display, Formatter};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::HostFileName;

use crate::store::save_name::SaveName;

/// Where a save is kept: its file's name without the extension, an id of the store's that the player never types. A
/// slot the store makes is portable to every host, whatever the save's [`SaveName`]: lowercase ASCII letters, digits,
/// `-` and `_`, so no file system refuses it, folds its case into another's or spells it otherwise on a listing.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SaveSlot(HostFileName);

impl SaveSlot {
  /// Longest slot made from a name, in bytes, before a number setting it apart from another.
  pub const MAX_LEN: usize = 40;

  /// The slot of quick-save `number`, counted from 1.
  pub fn quick(number: usize) -> Self {
    Self(HostFileName::new(&format!("quicksave_{number}"), "Quick-save slot").unwrap_or_else(|_| unreachable!()))
  }

  /// Validates the slot a file in the saves directory is named by.
  ///
  /// # Errors
  ///
  /// When it is not one file name, as [`HostFileName::new`] refuses, or starts with a dot, as a staged write's hidden
  /// sibling does.
  pub fn new(slot: &str) -> XrfResult<Self> {
    if slot.starts_with('.') {
      return Err(XrfError::invalid(format!(
        "Save slot '{slot}' starts with a dot, which hides a file"
      )));
    }

    Ok(Self(HostFileName::new(slot, "Save slot")?))
  }

  /// Makes the slot a save named `name` is first offered: its letters and digits lowercased, every other run of
  /// characters one `_`, cut to [`Self::MAX_LEN`]; `save` when that leaves nothing, or a name Windows keeps for a
  /// device.
  pub fn from_name(name: &SaveName) -> Self {
    let mut slot: String = String::with_capacity(Self::MAX_LEN);

    for character in name.as_str().chars() {
      if slot.len() == Self::MAX_LEN {
        break;
      }

      if character.is_ascii_alphanumeric() || character == '-' {
        slot.push(character.to_ascii_lowercase());
      } else if !slot.is_empty() && !slot.ends_with('_') {
        slot.push('_');
      }
    }

    let slot: &str = match slot.trim_end_matches('_') {
      "" => "save",
      slot => slot,
    };

    Self::new(slot).unwrap_or_else(|_| Self::new(&format!("save_{slot}")).unwrap_or_else(|_| unreachable!()))
  }

  /// The same slot set apart by `number`, as `name_2`, for a name whose first slot is taken.
  pub fn with_number(&self, number: usize) -> Self {
    Self::new(&format!("{}_{number}", self.as_str())).unwrap_or_else(|_| unreachable!())
  }

  /// Whether quick-saves rotate over it, so no named save is kept there.
  pub fn is_quick(&self) -> bool {
    self
      .as_str()
      .strip_prefix("quicksave_")
      .is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
  }

  pub fn as_str(&self) -> &str {
    self.0.as_str()
  }

  /// Its file's name with `extension`.
  pub(crate) fn with_extension(&self, extension: &str) -> HostFileName {
    self.0.with_extension(extension)
  }
}

impl Display for SaveSlot {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.as_str())
  }
}
