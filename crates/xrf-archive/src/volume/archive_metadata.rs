use crate::volume::{ArchiveDescriptor, ArchiveHeaderItem};

/// The `[header]` text a volume's metadata chunk carries, which names where its entries unpack, read with the lexical
/// rules `CInifile::Load` applies to it.
pub struct ArchiveMetadata;

impl ArchiveMetadata {
  /// The section name every reader of the metadata asks for.
  const SECTION: &str = "header";

  /// The `[header]` items of decoded metadata `text` as the engine loads them, a later line replacing an earlier one of
  /// the same key, or `None` when no line opens `[header]`.
  ///
  /// Each line loses its comment, and a line opening with `[` names a section up to its first `]`, without case. A
  /// value with an odd quote, which the engine continues onto the next lines, is read from its own line alone.
  pub fn read_header(text: &str) -> Option<Vec<ArchiveHeaderItem>> {
    let mut items: Option<Vec<ArchiveHeaderItem>> = None;
    let mut is_in_header: bool = false;

    for line in text.lines() {
      let line: &str = Self::strip_comment(line.trim());

      if let Some(rest) = line.strip_prefix('[') {
        is_in_header = rest
          .split_once(']')
          .is_some_and(|(name, _)| name.eq_ignore_ascii_case(Self::SECTION));

        if is_in_header {
          items.get_or_insert_with(Vec::new);
        }

        continue;
      }

      let Some(items) = items.as_mut().filter(|_| is_in_header) else {
        continue;
      };
      let (key, value) = line.split_once('=').unwrap_or((line, ""));
      let item: ArchiveHeaderItem = ArchiveHeaderItem {
        key: key.trim().to_owned(),
        value: Self::strip_unquoted_whitespace(value),
      };

      // A line with no name is dropped, as a read-only `CInifile` drops it.
      if item.key.is_empty() {
        continue;
      }

      match items.iter_mut().find(|existing| existing.key == item.key) {
        Some(existing) => *existing = item,
        None => items.push(item),
      }
    }

    items
  }

  /// The `[header] entry_point` of decoded metadata `text` as written, or `None` when the header names no entry point.
  pub(crate) fn find_entry_point(text: &str) -> Option<String> {
    Self::read_header(text)?
      .into_iter()
      .find(|item| item.key == "entry_point" && !item.value.is_empty())
      .map(|item| item.value)
  }

  /// An entry point without its leading `$alias$\`, the root alias an unpack does not recreate.
  pub(crate) fn find_root_path(entry_point: &str) -> String {
    Self::strip_root_alias(entry_point).to_owned()
  }

  /// The text the engine puts before every entry name of a volume under `$fs_root$`, given its entry point or `None`
  /// for a volume without metadata (`CLocatorAPI::ProcessArchive`).
  ///
  /// The `gamedata` literal and a volume without metadata both give `gamedata\`. Any other entry point loses its alias,
  /// which always stands for `$fs_root$` there, and keeps the rest as written, separators as backslashes: the engine
  /// concatenates it with each name, so `$fs_root$\gamedata` without a trailing `\` puts `configs\system.ltx` at
  /// `gamedataconfigs\system.ltx`. Leading separators are dropped, as the tools have always read them.
  pub(crate) fn resolve_mount_prefix(entry_point: Option<&str>) -> String {
    match entry_point {
      Some(entry_point) if !entry_point.eq_ignore_ascii_case(ArchiveDescriptor::GAMEDATA_DIRECTORY) => {
        Self::strip_root_alias(entry_point)
          .replace('/', "\\")
          .trim_start_matches('\\')
          .to_owned()
      }
      _ => format!("{}\\", ArchiveDescriptor::GAMEDATA_DIRECTORY),
    }
  }

  /// A line without its comment: from the first `;`, or from the first `/` when a second follows it. A comment
  /// character between a pair of quotes is text, and then the line is kept whole.
  fn strip_comment(line: &str) -> &str {
    let semicolon: Option<usize> = line.find(';');
    let slashes: Option<usize> = line.find('/').filter(|&slash| line[slash + 1..].starts_with('/'));
    let Some(start) = semicolon.into_iter().chain(slashes).min() else {
      return line;
    };
    let is_quoted: bool = line[..start]
      .find('"')
      .is_some_and(|open| line[open + 1..].find('"').is_some_and(|close| open + 1 + close > start));

    if is_quoted { line } else { &line[..start] }
  }

  /// A value as `_parse` keeps it: whitespace outside quotes removed wherever it stands, the quotes themselves kept.
  fn strip_unquoted_whitespace(value: &str) -> String {
    let mut is_quoted: bool = false;

    value
      .chars()
      .filter(|&character| {
        if character == '"' {
          is_quoted = !is_quoted;
        }

        is_quoted || !matches!(character, ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r')
      })
      .collect()
  }

  /// Whether `CLocatorAPI::LoadArchive` can mount an entry point where its entries can be found: the `gamedata`
  /// literal, without case, or a value opening with `$` that holds a `\`, its path after the alias ending in a
  /// separator with one between each directory. Any other value trips its leading-`$` assertion, a `$` value with no
  /// `\` makes it take the whole value as the alias and read past the end of it, one ending without a separator joins
  /// its last directory onto every entry name, and a doubled separator registers a path no lookup spells.
  pub fn is_mountable_entry_point(entry_point: &str) -> bool {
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

    (path.is_empty() || path.ends_with('\\')) && !path.starts_with('\\') && !path.contains("\\\\")
  }

  /// The entry point without its alias: for a value opening with `$`, everything after its first `\`, since
  /// `LoadArchive` takes the alias up to there whatever it spells and mounts the rest under `$fs_root$`. A `$` value with
  /// no `\` leaves nothing; any other value is kept as it stands.
  fn strip_root_alias(entry_point: &str) -> &str {
    if !entry_point.starts_with('$') {
      return entry_point;
    }

    entry_point.split_once('\\').map_or("", |(_, path)| path)
  }
}

#[cfg(test)]
mod tests {
  use super::ArchiveMetadata;
  use crate::volume::ArchiveHeaderItem;

  fn root_of(text: &str) -> Option<String> {
    ArchiveMetadata::find_entry_point(text).map(|entry_point| ArchiveMetadata::find_root_path(&entry_point))
  }

  #[test]
  fn the_entry_point_loses_its_root_alias() {
    assert_eq!(
      root_of("[header]\nauto_load = true\nentry_point = $game_data$\\levels\\\n").as_deref(),
      Some("levels\\")
    );
    assert_eq!(root_of("[header]\n  entry_point=gamedata").as_deref(), Some("gamedata"));
    assert_eq!(
      root_of("[header]\r\nentry_point = $fs_root$\\\r\n").as_deref(),
      Some("")
    );
  }

  #[test]
  fn a_commented_header_reads_as_the_uncommented_one() {
    let plain: Option<String> = root_of("[header]\nauto_load = true\nentry_point = $fs_root$\\gamedata\\\n");

    assert_eq!(plain.as_deref(), Some("gamedata\\"));

    for text in [
      "[header] ; archive metadata\nauto_load = true\nentry_point = $fs_root$\\gamedata\\\n",
      "[header]\nauto_load = true\nentry_point = $fs_root$\\gamedata\\ ; installed content\n",
      "[header] // archive metadata\nentry_point = $fs_root$\\gamedata\\// installed content\n",
      "; leading comment\n[Header]\n  entry_point =   $fs_root$\\gamedata\\   \n",
    ] {
      assert_eq!(root_of(text), plain, "{text:?}");
    }
  }

  #[test]
  fn a_comment_ending_in_a_section_name_opens_nothing() {
    assert_eq!(root_of("; comment [header]\nentry_point = gamedata"), None);
    assert_eq!(ArchiveMetadata::read_header("; [header]"), None);
  }

  #[test]
  fn an_entry_point_outside_the_header_section_is_ignored() {
    assert_eq!(root_of("entry_point = gamedata\n[header]\nauto_load = true"), None);
    assert_eq!(root_of("[header]\n[other]\nentry_point = gamedata"), None);
  }

  #[test]
  fn a_later_entry_point_replaces_an_earlier_one_and_an_empty_one_names_none() {
    assert_eq!(
      root_of("[header]\nentry_point = gamedata\nentry_point = $fs_root$\\levels\\").as_deref(),
      Some("levels\\")
    );
    assert_eq!(root_of("[header]\nentry_point = ; nothing"), None);
    // Keys keep their case, as `CInifile` compares them.
    assert_eq!(root_of("[header]\nEntry_Point = gamedata"), None);
  }

  #[test]
  fn values_lose_unquoted_whitespace_and_keep_quoted_comments() {
    assert_eq!(
      ArchiveMetadata::read_header("[header]\ncreator = \"GSC; Game World\" ; studio\nlevel name = a b\nflag\n"),
      Some(vec![
        ArchiveHeaderItem {
          key: String::from("creator"),
          // The first `;` sits inside the quotes, so the engine keeps the line whole, its trailing comment included.
          value: String::from("\"GSC; Game World\";studio"),
        },
        ArchiveHeaderItem {
          key: String::from("level name"),
          value: String::from("ab"),
        },
        ArchiveHeaderItem {
          key: String::from("flag"),
          value: String::new(),
        },
      ])
    );
  }

  #[test]
  fn a_single_slash_does_not_open_a_comment() {
    assert_eq!(
      ArchiveMetadata::strip_comment("entry_point = $fs_root$/gamedata/ ; x"),
      "entry_point = $fs_root$/gamedata/ "
    );
    // The engine only looks at the first slash, so a later pair behind a lone one is text.
    assert_eq!(ArchiveMetadata::strip_comment("a = b/c//d"), "a = b/c//d");
  }

  #[test]
  fn a_volume_registers_under_the_file_system_root_or_at_gamedata_without_metadata() {
    for (entry_point, prefix) in [
      (Some("$fs_root$\\gamedata\\configs\\"), "gamedata\\configs\\"),
      (Some("$game_data$\\levels/"), "levels\\"),
      (Some("gamedata"), "gamedata\\"),
      (Some("GameData"), "gamedata\\"),
      (Some("$fs_root$\\"), ""),
      (Some("$fs_root$\\\\gamedata\\"), "gamedata\\"),
      (None, "gamedata\\"),
    ] {
      assert_eq!(
        ArchiveMetadata::resolve_mount_prefix(entry_point),
        prefix,
        "{entry_point:?}"
      );
    }
  }

  #[test]
  fn an_entry_point_without_a_trailing_separator_is_joined_as_the_engine_joins_it() {
    // `xr_strcat` then `strconcat`: only the `gamedata` literal gains a separator.
    assert_eq!(
      ArchiveMetadata::resolve_mount_prefix(Some("$fs_root$\\gamedata")),
      "gamedata"
    );
    assert_eq!(
      ArchiveMetadata::resolve_mount_prefix(Some("$fs_root$\\gamedata\\configs")),
      "gamedata\\configs"
    );
  }

  #[test]
  fn an_alias_is_everything_up_to_the_first_backslash_whatever_it_spells() {
    for (entry_point, root) in [
      ("$game_data$\\meshes", "meshes"),
      ("$$\\meshes", "meshes"),
      ("$game data$\\meshes", "meshes"),
      ("$fs_root$\\gamedata\\configs\\", "gamedata\\configs\\"),
      // No `\` leaves no path: the engine reads past such a value, and the packer refuses one.
      ("$game_data$meshes", ""),
      ("gamedata", "gamedata"),
    ] {
      assert_eq!(ArchiveMetadata::strip_root_alias(entry_point), root, "'{entry_point}'");
    }
  }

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
        ArchiveMetadata::is_mountable_entry_point(entry_point),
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
        !ArchiveMetadata::is_mountable_entry_point(entry_point),
        "'{entry_point}'"
      );
    }
  }
}
