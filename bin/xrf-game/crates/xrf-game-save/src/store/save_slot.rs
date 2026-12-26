use std::fmt::{self, Display, Formatter};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::HostFileName;

use crate::store::save_name::SaveName;

/// File name of a save without its extension, chosen by the store and never typed by the player.
///
/// A slot made from a [`SaveName`] uses lowercase ASCII letters, digits, `-` and `_`, so every file system accepts it
/// and no two slots differ by case alone.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SaveSlot(HostFileName);

impl SaveSlot {
  /// Longest slot made from a name, in bytes, without the number that makes it unique.
  pub const MAX_LEN: usize = 40;

  /// Creates the slot of quick-save `number`, counted from 1.
  pub fn quick(number: usize) -> Self {
    Self(HostFileName::new(&format!("quicksave_{number}"), "Quick-save slot").unwrap_or_else(|_| unreachable!()))
  }

  /// Creates the slot of a file in the saves directory.
  ///
  /// # Errors
  ///
  /// Returns an error when `slot` is not a single file name ([`HostFileName::new`]) or starts with a dot, as a staged
  /// file does.
  pub fn new(slot: &str) -> XrfResult<Self> {
    if slot.starts_with('.') {
      return Err(XrfError::invalid(format!(
        "Save slot '{slot}' starts with a dot, which hides a file"
      )));
    }

    Ok(Self(HostFileName::new(slot, "Save slot")?))
  }

  /// Creates the first slot to try for a save named `name`.
  ///
  /// Letters and digits are lowercased, any other run of characters becomes one `_`, and the result is cut to
  /// [`Self::MAX_LEN`]. An empty result becomes `save`, and a device name reserved by Windows gets the prefix `save_`.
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

  /// Returns this slot with `number` appended, as in `name_2`, for a slot that is taken.
  pub fn with_number(&self, number: usize) -> Self {
    Self::new(&format!("{}_{number}", self.as_str())).unwrap_or_else(|_| unreachable!())
  }

  /// Returns whether the slot belongs to the quick-save rotation, so no named save may use it.
  pub fn is_quick(&self) -> bool {
    self
      .as_str()
      .strip_prefix("quicksave_")
      .is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
  }

  pub fn as_str(&self) -> &str {
    self.0.as_str()
  }

  /// Returns the file name with `extension`.
  pub(crate) fn with_extension(&self, extension: &str) -> HostFileName {
    self.0.with_extension(extension)
  }
}

impl Display for SaveSlot {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.as_str())
  }
}
