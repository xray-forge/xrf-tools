use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::project::describe::translation_gamedata_reader::TranslationGamedataReader;
use crate::xml::translation_identity::TranslationIdentity;
use crate::xml::translation_table_entry::TranslationTableEntry;
use crate::xml::translation_xml_reader::TranslationXmlReader;

/// One language's text as the game looks it up: every string table directly in its language directory merged by id, as
/// `CStringTable::Load` fills its table. A read model for showing text, holding none of what an editor needs to write
/// it back.
#[derive(Clone, Debug, Default)]
pub struct TranslationTable {
  texts: HashMap<String, String>,
}

impl TranslationTable {
  /// Reads every string table in `directory`, the `configs\text\<language>` of a mounted tree, its bytes decoded as the
  /// game draws `language`. A table nested below the directory is not read, as the game never loads it; one that does
  /// not read is logged and skipped, costing its own strings alone. A repeated id keeps its last text, the one the
  /// game's table ends with.
  ///
  /// # Errors
  ///
  /// Returns an error when `directory` is not a logical path the search can list.
  pub fn read_in(search: &XraySearch, directory: &str, language: &str) -> XrfResult<Self> {
    let mut texts: HashMap<String, String> = HashMap::default();
    let mut tables: Vec<XrayAsset> = search
      .list_children(directory)?
      .files
      .into_iter()
      .filter(TranslationGamedataReader::is_string_table)
      .collect();

    // Name order, so which of two tables repeating an id wins does not hang on the listing.
    tables.sort_by(|left, right| left.get_logical_path().as_str().cmp(right.get_logical_path().as_str()));

    for asset in &tables {
      let identity: TranslationIdentity<'_> = TranslationIdentity {
        file_name: asset.get_logical_path().file_name(),
        directory_name: Some(language),
      };

      match search
        .read_asset(asset)
        .and_then(|data| TranslationXmlReader::parse(identity, &data))
      {
        Ok(entries) => texts.extend(entries.into_iter().map(|TranslationTableEntry { id, text }| (id, text))),
        Err(error) => log::warn!(
          "String table '{}' does not read, so its strings show as their ids: {error}",
          asset.get_logical_path()
        ),
      }
    }

    Ok(Self { texts })
  }

  /// Sets the text of `id`, as a table read later in the game's order does.
  pub fn insert(&mut self, id: impl Into<String>, text: impl Into<String>) {
    self.texts.insert(id.into(), text.into());
  }

  /// The text of `id`; `None` for an id no table holds.
  pub fn get(&self, id: &str) -> Option<&str> {
    self.texts.get(id).map(String::as_str)
  }

  pub fn len(&self) -> usize {
    self.texts.len()
  }

  pub fn is_empty(&self) -> bool {
    self.texts.is_empty()
  }
}
