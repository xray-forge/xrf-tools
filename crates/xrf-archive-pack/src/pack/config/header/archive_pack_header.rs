use serde::{Deserialize, Serialize};
use xray_archive::{ArchiveHeaderItem, ArchiveMetadata};
use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor};
use xrf_error::{XrfError, XrfResult};

use crate::pack::config::ArchivePackHeaderEntry;

/// Entries of the `[header]` that chunk 666 stores in every volume.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ArchivePackHeader(Vec<ArchivePackHeaderEntry>);

impl ArchivePackHeader {
  /// First line of the header text.
  const SECTION: &str = "[header]";

  /// Mount point of a packed `gamedata` tree.
  const DEFAULT_ENTRY_POINT: &str = "$fs_root$\\gamedata\\";

  const KEY_AUTO_LOAD: &str = "auto_load";

  const KEY_ENTRY_POINT: &str = "entry_point";

  /// Keys `CLocatorAPI` reads without checking that they exist.
  const REQUIRED_KEYS: [&str; 2] = [Self::KEY_AUTO_LOAD, Self::KEY_ENTRY_POINT];

  pub fn new(entries: Vec<ArchivePackHeaderEntry>) -> Self {
    Self(entries)
  }

  /// Returns the entries in the order they are written.
  pub fn entries(&self) -> &[ArchivePackHeaderEntry] {
    &self.0
  }

  /// Returns the mount point the header names.
  pub(crate) fn find_entry_point(&self) -> Option<&str> {
    self
      .0
      .iter()
      .find(|entry| entry.key == Self::KEY_ENTRY_POINT)
      .map(|entry| entry.value.as_str())
  }

  /// Lists the keys an `.xrfdb` volume drops, since it stores only the entry point. Entries equal to the default
  /// header's are left out.
  pub(crate) fn list_unstored_keys(&self) -> Vec<&str> {
    let default: Self = Self::default();

    self
      .0
      .iter()
      .filter(|entry| entry.key != Self::KEY_ENTRY_POINT && !default.0.contains(entry))
      .map(|entry| entry.key.as_str())
      .collect()
  }

  /// Returns the header with `overrides` applied by key, keeping the order of its own entries.
  ///
  /// Keys match without case and keep the header's spelling, because the engine matches keys exactly and would ignore
  /// an `Entry_Point` added beside `entry_point`.
  #[must_use]
  pub fn with_overrides(mut self, overrides: &[ArchivePackHeaderEntry]) -> Self {
    for override_entry in overrides {
      match self
        .0
        .iter_mut()
        .find(|entry| entry.key.eq_ignore_ascii_case(&override_entry.key))
      {
        Some(existing) => existing.value.clone_from(&override_entry.value),
        None => self.0.push(override_entry.clone()),
      }
    }

    self
  }

  /// Returns the text of chunk 666: the section line, then one `<key> = <value>` line per entry, each ending in CRLF.
  pub fn to_text(&self) -> String {
    let mut text: String = format!("{}\r\n", Self::SECTION);

    for entry in &self.0 {
      text.push_str(&entry.key);
      text.push_str(" = ");
      text.push_str(&entry.value);
      text.push_str("\r\n");
    }

    text
  }

  /// Refuses a header the engine would fail to load or would read differently.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an entry the engine reads back differently ([`Self::require_read_as_written`]), a key
  /// named twice, a missing `auto_load` or `entry_point`, and an `entry_point` the engine cannot mount
  /// ([`Self::is_mountable_entry_point`]).
  pub(crate) fn require_loadable(&self) -> XrfResult {
    for entry in &self.0 {
      Self::require_read_as_written(entry)?;
    }

    self.require_distinct_keys()?;

    // Case matters: `CInifile` lower-cases section names but finds keys with `strcmp`.
    for key in Self::REQUIRED_KEYS {
      if !self.0.iter().any(|entry| entry.key == key) {
        return Err(XrfError::invalid(format!(
          "The archive header names no '{key}'. 'CLocatorAPI' reads it without checking whether it is there, so a \
           volume without it stops the engine on load rather than mounting oddly. Add it, or drop the header \
           entirely to write a volume with no header chunk."
        )));
      }
    }

    let Some(entry_point) = self.find_entry_point() else {
      return Ok(());
    };

    if !Self::is_mountable_entry_point(entry_point) {
      return Err(XrfError::invalid(format!(
        "Archive header entry point '{entry_point}' is neither 'gamedata' nor an alias followed by a path ending in \
         a separator, such as '$fs_root$\\gamedata\\'. 'CLocatorAPI::LoadArchive' asserts on the leading '$' and \
         reads the path after the alias's first '\\', so the engine stops on load or reads past the value, and it \
         joins that path to every entry name as it stands, so one without a trailing separator runs into the names."
      )));
    }

    Ok(())
  }

  /// Returns whether the engine can mount `entry_point`: the `gamedata` literal in any case, or `$alias$\` followed by
  /// single-separated directories ending in a separator.
  ///
  /// Other values crash `CLocatorAPI::LoadArchive` or register paths no lookup reaches.
  fn is_mountable_entry_point(entry_point: &str) -> bool {
    if entry_point.eq_ignore_ascii_case(ArchiveDescriptor::GAMEDATA_DIRECTORY) {
      return true;
    }

    if !entry_point.starts_with('$') {
      return false;
    }

    let Some((_, path)) = entry_point.split_once('\\') else {
      return false;
    };

    let path: String = path.replace('/', "\\");

    path.is_empty() || (path.ends_with('\\') && ArchiveDataRoot::is_spelled(&path))
  }

  /// Refuses an entry whose line the engine reads back as another key or value.
  ///
  /// Reads the line back as `CInifile` does, which catches a line break, a comment outside quotes, an `=` in the key, a
  /// key opening a section, and whitespace dropped from an unquoted value. An unclosed quote is checked separately,
  /// because the engine reads on into the following lines.
  fn require_read_as_written(entry: &ArchivePackHeaderEntry) -> XrfResult {
    let line: String = format!("{} = {}", entry.key, entry.value);

    if entry.value.matches('"').count() % 2 == 1 {
      return Err(XrfError::invalid(format!(
        "Archive header entry '{line}' opens a quote it never closes, so the engine reads the lines after it into \
         the same value. Close the quote."
      )));
    }

    let read: Vec<ArchiveHeaderItem> =
      ArchiveMetadata::read_header(&Self(vec![entry.clone()]).to_text()).unwrap_or_default();

    if let [item] = read.as_slice()
      && item.key == entry.key
      && item.value == entry.value
    {
      return Ok(());
    }

    let reading: String = match read.as_slice() {
      [] => String::from("no entry at all"),
      items => items
        .iter()
        .map(|item| format!("'{} = {}'", item.key, item.value))
        .collect::<Vec<String>>()
        .join(" and "),
    };

    Err(XrfError::invalid(format!(
      "Archive header entry '{line}' would reach the engine as {reading}. A header line keeps whitespace only inside \
       quotes and holds no line break or comment (';' or '//') outside them, so quote a value with spaces, as \
       \"My Mod\"."
    )))
  }

  /// Refuses a key named twice, without case.
  ///
  /// Of two equal keys the engine keeps only the later one. Two keys that differ in case are separate to the engine but
  /// look like one to a person.
  fn require_distinct_keys(&self) -> XrfResult {
    for (index, entry) in self.0.iter().enumerate() {
      let Some(earlier) = self.0[..index]
        .iter()
        .find(|earlier| earlier.key.eq_ignore_ascii_case(&entry.key))
      else {
        continue;
      };

      return Err(if earlier.key == entry.key {
        XrfError::invalid(format!(
          "The archive header names '{}' twice, and the engine keeps only the later value. Keep one.",
          entry.key
        ))
      } else {
        XrfError::invalid(format!(
          "The archive header names both '{}' and '{}', which differ only in case. The engine reads them as two keys \
           and finds a required key only as spelled; keep one, in the spelling it means.",
          earlier.key, entry.key
        ))
      });
    }

    Ok(())
  }
}

impl Default for ArchivePackHeader {
  /// Returns the header written unless a configuration supplies its own: loaded at startup, mounted as `gamedata`.
  fn default() -> Self {
    Self(vec![
      ArchivePackHeaderEntry::new(Self::KEY_AUTO_LOAD, "true"),
      ArchivePackHeaderEntry::new(Self::KEY_ENTRY_POINT, Self::DEFAULT_ENTRY_POINT),
    ])
  }
}

#[cfg(test)]
mod tests {
  use super::ArchivePackHeader;

  #[test]
  fn an_entry_point_is_mountable_as_gamedata_or_an_alias_with_a_path() {
    for entry_point in [
      "gamedata",
      "GameData",
      "$fs_root$\\gamedata\\",
      "$$\\meshes\\",
      "$fs_root$\\levels/",
      "$fs_root$\\",
    ] {
      assert!(
        ArchivePackHeader::is_mountable_entry_point(entry_point),
        "'{entry_point}'"
      );
    }

    for entry_point in [
      "mydata\\",
      "$game_data$",
      "\"$fs_root$\\gamedata\\\"",
      "",
      "$fs_root$\\gamedata",
      "$$\\meshes",
      "$fs_root$\\gamedata\\\\",
      "$fs_root$\\\\gamedata\\",
      "$fs_root$\\gamedata\\\\configs\\",
    ] {
      assert!(
        !ArchivePackHeader::is_mountable_entry_point(entry_point),
        "'{entry_point}'"
      );
    }
  }
}
