use std::path::{Path, PathBuf};

use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::{XrayExtension, XrayExtensionOf};
use xrf_fs::format_path;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch, XrayTransaction};

use crate::json::translation_json_writer::TranslationJsonWriter;
use crate::project::describe::translation_file::TranslationFile;
use crate::project::describe::translation_project_descriptor::TranslationProjectDescriptor;
use crate::project::describe::translation_source::TranslationSource;
use crate::text::translation_edit::TranslationEdit;
use crate::xml::translation_xml_writer::TranslationXmlWriter;

/// Editor of translation files in either format.
///
/// The `language` argument matters only for JSON, where one file carries every language. The parent directory of an XML
/// file gives its language.
pub struct TranslationEditor;

impl TranslationEditor {
  /// Applies edits to a host file in place.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or replaced, is neither JSON nor XML, cannot represent a value, or
  /// would hold a string table line the game refuses.
  pub fn apply_edits(path: &Path, language: &str, edits: &[TranslationEdit]) -> XrfResult {
    match XrayExtensionOf::of_path(path).known() {
      Some(XrayExtension::Json) => TranslationJsonWriter::apply_edits(path, language, edits),
      Some(XrayExtension::Xml) => TranslationXmlWriter::apply_edits(path, edits),
      _ => Err(XrfError::invalid(format!(
        "Translation '{}' is not a file this can write",
        format_path(path)
      ))),
    }
  }

  /// Builds one transaction that saves the edits of several files, given by file and then language, together or not at
  /// all.
  ///
  /// Each copy is rendered from the bytes `search` reads now. The languages of one JSON source are applied in language
  /// order, so the result does not depend on the order of `edits`. The commit refuses an archived copy and does not
  /// override it with a loose one ([`XrayTransaction::with_write_in_place`]).
  ///
  /// # Errors
  ///
  /// Returns a not-found error when `project` lacks a file or its language, or `search` no longer holds the copy, and
  /// an error when a copy cannot be read or rendered.
  pub fn build_save_transaction(
    search: &XraySearch,
    project: &TranslationProjectDescriptor,
    edits: &HashMap<String, HashMap<String, Vec<TranslationEdit>>>,
  ) -> XrfResult<XrayTransaction> {
    let mut rewritten: BTreeMap<XrayLogicalPath, Vec<u8>> = BTreeMap::new();

    for (file, file_edits) in edits {
      let entry: &TranslationFile = project
        .files
        .get(file)
        .ok_or_else(|| XrfError::not_found(format!("Translations file '{file}' is not part of the project")))?;

      Self::render_file(search, file, entry, file_edits, &mut rewritten)?;
    }

    rewritten.into_iter().try_fold(
      XrayTransaction::new(search).with_write_in_place(),
      |transaction, (path, bytes)| transaction.with_write(path.as_str(), bytes),
    )
  }

  /// Returns the bytes of a file after `edits` to one language, given its bytes in `existing`, for a commit through the
  /// VFS.
  ///
  /// The logical path gives the format and, for XML, the language.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the file cannot be parsed, is neither JSON nor XML, cannot represent a value, or
  /// would hold a line the game refuses.
  pub fn render_edits(
    logical_path: &XrayLogicalPath,
    existing: &[u8],
    language: &str,
    edits: &[TranslationEdit],
  ) -> XrfResult<Vec<u8>> {
    let path: PathBuf = logical_path.to_host_relative_path();

    match XrayExtensionOf::of_path(&path).known() {
      Some(XrayExtension::Json) => {
        TranslationJsonWriter::render_edits(logical_path.as_str(), existing, language, edits)
      }
      Some(XrayExtension::Xml) => TranslationXmlWriter::render_edits(&path, existing, edits),
      _ => Err(XrfError::invalid(format!(
        "Translation '{logical_path}' is not a file this can write"
      ))),
    }
  }

  /// Renders one file's edits into `rewritten`, each language over the result of the earlier ones.
  fn render_file(
    search: &XraySearch,
    file: &str,
    entry: &TranslationFile,
    edits: &HashMap<String, Vec<TranslationEdit>>,
    rewritten: &mut BTreeMap<XrayLogicalPath, Vec<u8>>,
  ) -> XrfResult {
    let mut languages: Vec<(&String, &Vec<TranslationEdit>)> =
      edits.iter().filter(|(_, edits)| !edits.is_empty()).collect();

    languages.sort_by_key(|(language, _)| *language);

    for (language, language_edits) in languages {
      let source: &TranslationSource = entry.sources.get(language).ok_or_else(|| {
        XrfError::not_found(format!(
          "Translations file '{file}' has nothing on disk for '{language}'"
        ))
      })?;
      let asset: XrayAsset = search.find(&source.logical_path)?.ok_or_else(|| {
        XrfError::not_found(format!(
          "Translations file '{}' is no longer in the mounted roots",
          source.logical_path
        ))
      })?;

      log::info!(
        "Saving {} edits to {} ({language})",
        language_edits.len(),
        source.logical_path
      );

      let existing: Vec<u8> = match rewritten.remove(asset.get_logical_path()) {
        Some(bytes) => bytes,
        None => search.read_asset(&asset)?,
      };
      let bytes: Vec<u8> = Self::render_edits(asset.get_logical_path(), &existing, language, language_edits)?;

      rewritten.insert(asset.get_logical_path().clone(), bytes);
    }

    Ok(())
  }
}
