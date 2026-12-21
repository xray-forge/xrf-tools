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

/// Saves edits into whichever kind of translation file holds them.
///
/// The language matters for JSON, where one file carries all of them, and is already decided by the path for XML,
/// where the parent directory says which language it is.
pub struct TranslationEditor;

impl TranslationEditor {
  /// Apply edits to a file on the host, in place.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the file cannot be replaced, and an invalid error for an unreadable file, a value the
  /// target cannot represent, a file this does not know how to write, or an edit that leaves a string table line the
  /// game refuses.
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

  /// One transaction saving the pending edits of every file `edits` names, keyed by file and then language, over what
  /// `search` reads of each copy now: the files are written together or not at all.
  ///
  /// Each copy is rendered from its current bytes ([`Self::render_edits`]); a JSON source holds every language, so its
  /// languages apply one over the other, in language order so the file comes out the same however the edits arrived. A
  /// copy is saved where it is ([`XrayTransaction::with_write_in_place`]): its commit refuses an archived one, as the
  /// project's editability promised, rather than override it with a loose copy.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when `project` holds no such file, a language has no copy, or its copy is no longer in
  /// `search`, and whatever reading or rendering a copy answers.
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

  /// The bytes one language's copy of a file holds once `edits` are applied to `existing`, what it holds now: the
  /// rewrite [`Self::apply_edits`] makes, for a caller that commits it through the VFS rather than writing it in place.
  ///
  /// Addressed by logical path rather than the path the descriptor recorded, because that one is *portable* — a form
  /// built for showing, and lossy by construction — and because the commit, not this, decides which file is written.
  /// The logical path says which kind of file it is and, for XML, which language.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an unreadable file, a value the file cannot represent, a file this does not know how
  /// to write, or an edit that leaves a line the game refuses.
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

  /// Renders one file's edits, by language, into `rewritten`, each over what an earlier language left of its copy.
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
