use std::path::Path;

use xrf_error::XrfResult;
use xrf_fs::read_file;

use crate::level::editable_level_guid::EditableLevelGuid;
use crate::part::editable_binary_part::EditableBinaryPart;
use crate::part::editable_text_part::EditableTextPart;

/// File of a scene's part directory, `<tool>.part` or a numbered `<tool>.partN`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditableLevelPart {
  Text(EditableTextPart),
  Binary(EditableBinaryPart),
}

impl EditableLevelPart {
  /// Extension of a tool's first part file; the next ones append their number.
  pub const EXTENSION: &str = "part";

  /// Returns whether the editor reads a file name as a tool's part, `<tool>.part` or `<tool>.partN`; a `.~part` copy is
  /// not one.
  pub fn is_part_file_name(file_name: &str) -> bool {
    let Some((tool, extension)) = file_name.rsplit_once('.') else {
      return false;
    };

    !tool.is_empty()
      && extension
        .strip_prefix(Self::EXTENSION)
        .is_some_and(|number| number.bytes().all(|byte| byte.is_ascii_digit()))
  }

  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or [`Self::read_from_bytes`] refuses it.
  pub fn read_from_path<P: AsRef<Path>>(path: &P, class_id: Option<u32>) -> XrfResult<Self> {
    let bytes: Vec<u8> = read_file(path, "Level part was not read")?;

    Self::read_from_bytes(bytes, class_id)
  }

  /// Reads a part as `EScene::LoadLevelPartLTX` does: one starting with `[` as text, any other as chunks with the
  /// stream of `class_id` ([`EditableBinaryPart::read_from_bytes`]).
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a part of the kind their first byte gives.
  pub fn read_from_bytes(bytes: Vec<u8>, class_id: Option<u32>) -> XrfResult<Self> {
    if bytes.first() == Some(&b'[') {
      Ok(Self::Text(EditableTextPart::read_from_bytes(&bytes)?))
    } else {
      Ok(Self::Binary(EditableBinaryPart::read_from_bytes(bytes, class_id)?))
    }
  }

  /// # Errors
  ///
  /// Returns an error when a text part would not read back as itself or a binary part's chunks cannot be framed.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    match self {
      Self::Text(part) => part.write_to_bytes(),
      Self::Binary(part) => part.write_to_bytes(),
    }
  }

  /// # Errors
  ///
  /// Returns an error when a text part's `[guid]` is missing or malformed.
  pub fn get_guid(&self) -> XrfResult<EditableLevelGuid> {
    match self {
      Self::Text(part) => part.get_guid(),
      Self::Binary(part) => Ok(part.guid),
    }
  }
}
