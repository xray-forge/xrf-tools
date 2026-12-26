use xrf_collections::OrderedMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_portable_path;
use xrf_translation::{TranslationGamedataReader, TranslationSourceReader};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XrayRoots, XraySearch};
use xrf_xml::XmlEngineSource;

use crate::conversation::dialog::Dialog;
use crate::conversation::dialog_element::DialogElement;
use crate::dialog_file::DialogFile;
use crate::dialog_listed_files::DialogListedFiles;
use crate::project::descriptor::dialog_descriptor::DialogDescriptor;
use crate::project::descriptor::dialog_file_descriptor::DialogFileDescriptor;
use crate::project::descriptor::dialog_project_descriptor::DialogProjectDescriptor;
use crate::project::descriptor::dialog_reference_descriptor::DialogReferenceDescriptor;
use crate::project::descriptor::dialog_summary_descriptor::DialogSummaryDescriptor;
use crate::project::dialog_finding::DialogFinding;
use crate::project::dialog_project_file::DialogProjectFile;
use crate::project::dialog_project_layout::DialogProjectLayout;
use crate::project::dialog_project_mode::DialogProjectMode;
use crate::project::text::dialog_text_index::DialogTextIndex;
use crate::project::text::dialog_text_language::DialogTextLanguage;

/// File name prefix of dialog files.
const DIALOG_FILE_PREFIX: &str = "dialog";

/// Open dialog project: the mounted roots and every dialog file under its dialogs prefix.
pub struct DialogProject {
  roots: XrayRoots,
  mode: DialogProjectMode,
  dialogs_prefix: String,
  translations_prefix: String,
  search: XraySearch,
  files: Vec<DialogProjectFile>,
  text: DialogTextIndex,
  findings: Vec<DialogFinding>,
  /// Lists of the `system.ltx` the project was opened over, or `None` when files were chosen by name.
  listed: Option<DialogListedFiles>,
}

impl DialogProject {
  /// Rule of the finding for a dialog file the engine cannot read either: a parse error, or an `#include` the tree does
  /// not hold. `XMLDocument::ParseFile` asserts on both.
  pub const UNREADABLE_RULE: &'static str = "dialog.unreadable";
  /// Rule of the finding for a dialog file the engine reads but the editable model does not, such as one whose dialogs
  /// come from an `#include`.
  pub const UNMODELLED_RULE: &'static str = "dialog.unmodelled";
  /// Directive the engine's config reader replaces with another file.
  const INCLUDE_DIRECTIVE: &'static [u8] = b"#include";
  /// Rule of the finding for a listed dialog file the roots do not hold.
  pub const MISSING_RULE: &'static str = "dialog.missing";

  /// Opens a project over roots, reading every dialog file under the layout's dialogs prefix.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, or a not-found error when they hold no dialog file under the
  /// prefix.
  pub fn open(roots: &XrayRoots, layout: &DialogProjectLayout) -> XrfResult<Self> {
    Self::from_search(roots.to_search_plan()?.open()?, roots, layout)
  }

  /// Opens a project over roots that are already mounted.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when the roots hold no dialog file under the dialogs prefix.
  pub fn from_search(search: XraySearch, roots: &XrayRoots, layout: &DialogProjectLayout) -> XrfResult<Self> {
    let dialogs_prefix: String = layout.get_dialogs_prefix().to_owned();
    let dialogs: XraySearch = search.clone().with_prefix(&dialogs_prefix)?;
    let assets: Vec<XrayAsset> = Self::list_dialog_assets(&dialogs);

    if assets.is_empty() {
      return Err(XrfError::not_found(format!(
        "No dialog files under '{dialogs_prefix}' in {}",
        roots.describe()
      )));
    }

    let mut files: Vec<DialogProjectFile> = Vec::new();
    let mut findings: Vec<DialogFinding> = Vec::new();

    for asset in assets {
      Self::read_into(&dialogs, &asset, &mut files, &mut findings);
    }

    Ok(Self::assemble(search, roots, layout, files, findings))
  }

  /// Opens a project over exactly the dialog files `[dialogs] files` in `system.ltx` lists, in list order, as
  /// `CPhraseDialog`'s id index reads them. A list entry is a file name under the dialogs prefix without `.xml`.
  ///
  /// A listed file that is missing or unreadable becomes a finding. Dialog files outside the list are not read, since
  /// the engine never loads them.
  pub fn from_listed(
    search: XraySearch,
    roots: &XrayRoots,
    layout: &DialogProjectLayout,
    listed: &DialogListedFiles,
  ) -> Self {
    let mut files: Vec<DialogProjectFile> = Vec::new();
    let mut findings: Vec<DialogFinding> = Vec::new();

    for name in &listed.dialogs {
      let logical_path: String = DialogListedFiles::resolve_logical_path(layout.get_dialogs_prefix(), name);

      match search.find(&logical_path) {
        Ok(Some(asset)) => Self::read_into(&search, &asset, &mut files, &mut findings),
        Ok(None) => findings.push(DialogFinding::new(
          Self::MISSING_RULE,
          Some(logical_path),
          format!("'{name}' is listed in system.ltx, but the tree holds no such file"),
        )),
        Err(error) => findings.push(DialogFinding::new(
          Self::UNREADABLE_RULE,
          Some(logical_path),
          error.to_string(),
        )),
      }
    }

    Self {
      listed: Some(listed.clone()),
      ..Self::assemble(search, roots, layout, files, findings)
    }
  }

  /// Reads one dialog file into the project's files, or records why it failed.
  ///
  /// The editable model does not follow an `#include`. A file it refuses, or one holding an `#include`, is read again
  /// as the engine reads configs, with includes expanded: a second failure is unreadable, a success is only unmodelled.
  fn read_into(
    search: &XraySearch,
    asset: &XrayAsset,
    files: &mut Vec<DialogProjectFile>,
    findings: &mut Vec<DialogFinding>,
  ) {
    let logical_path: String = asset.get_logical_path().as_str().to_owned();
    let bytes: Vec<u8> = match search.read_asset(asset) {
      Ok(bytes) => bytes,
      Err(error) => {
        findings.push(DialogFinding::new(
          Self::UNREADABLE_RULE,
          Some(logical_path),
          error.to_string(),
        ));

        return;
      }
    };
    let file: XrfResult<DialogFile> = DialogFile::read_from_bytes(&bytes);
    let is_including: bool = bytes
      .windows(Self::INCLUDE_DIRECTIVE.len())
      .any(|window| window == Self::INCLUDE_DIRECTIVE);

    if (file.is_err() || is_including)
      && let Err(error) = XmlEngineSource::parse(&bytes, &mut |path| search.read(path))
    {
      findings.push(DialogFinding::new(
        Self::UNREADABLE_RULE,
        Some(logical_path),
        error.to_string(),
      ));

      return;
    }

    match file {
      Ok(file) => {
        if is_including {
          findings.push(DialogFinding::new(
            Self::UNMODELLED_RULE,
            Some(logical_path.clone()),
            String::from("The file splices in another with #include, whose dialogs are not read here"),
          ));
        }

        for issue in file.get_issues() {
          findings.push(DialogFinding::new(
            "dialog.schema",
            Some(logical_path.clone()),
            issue.to_string(),
          ));
        }

        files.push(DialogProjectFile {
          logical_path,
          physical_path: asset.to_physical_path(),
          file,
        });
      }
      Err(error) => findings.push(DialogFinding::new(
        Self::UNMODELLED_RULE,
        Some(logical_path),
        error.to_string(),
      )),
    }
  }

  /// Builds the project from files already read, with the text tree of their lines.
  fn assemble(
    search: XraySearch,
    roots: &XrayRoots,
    layout: &DialogProjectLayout,
    files: Vec<DialogProjectFile>,
    mut findings: Vec<DialogFinding>,
  ) -> Self {
    let dialogs_prefix: String = layout.get_dialogs_prefix().to_owned();
    let translations_prefix: String = layout.get_translations_prefix().to_owned();
    let text: DialogTextIndex = if layout.is_text_skipped {
      DialogTextIndex::default()
    } else {
      Self::read_text(&search, roots, layout.mode, &translations_prefix, &mut findings)
    };

    Self {
      roots: roots.clone(),
      mode: layout.mode,
      dialogs_prefix,
      translations_prefix,
      search,
      files,
      text,
      findings,
      listed: None,
    }
  }

  /// Reads the text tree of the dialogs' lines from the mounted roots.
  fn read_text(
    search: &XraySearch,
    roots: &XrayRoots,
    mode: DialogProjectMode,
    prefix: &str,
    findings: &mut Vec<DialogFinding>,
  ) -> DialogTextIndex {
    // Both crates tell the same two layouts apart: XRF sources keep JSON beside the configs, and shipped gamedata keeps
    // XML per language under `configs\text`. There is no `From` between the two mode enums, because their defaults
    // differ.
    let read = match mode {
      DialogProjectMode::Source => TranslationSourceReader::read_in(search, roots, prefix),
      DialogProjectMode::Gamedata => TranslationGamedataReader::read_in(search, roots, prefix),
    };

    match read {
      Ok(descriptor) => {
        for finding in &descriptor.findings {
          findings.push(DialogFinding::new(
            format!("dialog.text.{}", finding.rule.trim_start_matches("translations.")),
            finding.subject.clone(),
            finding.message.clone(),
          ));
        }

        DialogTextIndex::from_descriptor(&descriptor)
      }
      Err(error) => {
        findings.push(DialogFinding::new(
          "dialog.text-unreadable",
          Some(prefix.to_owned()),
          format!("Dialog text could not be read, so phrases show their keys: {error}"),
        ));

        DialogTextIndex::default()
      }
    }
  }

  /// Lists every dialog asset a search reaches, in logical-path order.
  pub fn list_dialog_assets(search: &XraySearch) -> Vec<XrayAsset> {
    search
      .list_files()
      .into_iter()
      .filter(|asset| Self::is_dialog_logical_path(asset.get_logical_path()))
      .collect()
  }

  /// Returns whether the file name of a logical path marks it as dialog data.
  pub fn is_dialog_logical_path(logical_path: &XrayLogicalPath) -> bool {
    logical_path.has_extension(XrayExtension::Xml) && logical_path.file_name().starts_with(DIALOG_FILE_PREFIX)
  }

  pub fn get_mode(&self) -> DialogProjectMode {
    self.mode
  }

  /// Returns the roots this project was opened over, as the caller named them.
  pub fn get_roots(&self) -> &XrayRoots {
    &self.roots
  }

  pub fn get_dialogs_prefix(&self) -> &str {
    &self.dialogs_prefix
  }

  pub fn get_translations_prefix(&self) -> &str {
    &self.translations_prefix
  }

  /// Returns the search over the roots, for reading files beside the dialogs.
  pub fn get_search(&self) -> &XraySearch {
    &self.search
  }

  pub fn get_files(&self) -> &[DialogProjectFile] {
    &self.files
  }

  pub fn get_findings(&self) -> &[DialogFinding] {
    &self.findings
  }

  /// Returns the `system.ltx` lists the project was opened over, or `None` when files were chosen by name.
  pub fn get_listed(&self) -> Option<&DialogListedFiles> {
    self.listed.as_ref()
  }

  /// Finds the file at a logical path.
  pub fn find_file(&self, logical_path: &str) -> Option<&DialogProjectFile> {
    self
      .files
      .iter()
      .find(|file| file.get_logical_path().eq_ignore_ascii_case(logical_path))
  }

  /// Finds a dialog by its file and id, since several files may declare one id.
  pub fn find_dialog(&self, logical_path: &str, id: &str) -> Option<&Dialog> {
    self.find_file(logical_path)?.get_file().find_dialog(id)
  }

  /// Lists every file declaring a dialog id, in logical-path order.
  pub fn list_files_declaring(&self, id: &str) -> Vec<&DialogProjectFile> {
    self
      .files
      .iter()
      .filter(|file| file.get_file().find_dialog(id).is_some())
      .collect()
  }

  /// Returns the text tree this project resolves its phrase lines from.
  pub fn get_text(&self) -> &DialogTextIndex {
    &self.text
  }

  /// Lists the languages the text tree offers.
  pub fn list_languages(&self) -> &[String] {
    self.text.get_languages()
  }

  /// Describes one dialog with every phrase, its lines in `language`, or in the tree's first language when none is
  /// given. A language the tree does not hold resolves no line.
  pub fn describe_dialog(&self, logical_path: &str, id: &str, language: Option<&str>) -> Option<DialogDescriptor> {
    let file: &DialogProjectFile = self.find_file(logical_path)?;
    let dialog: &Dialog = file.get_file().find_dialog(id)?;
    let text: Option<DialogTextLanguage<'_>> = language
      .or_else(|| self.text.get_default_language())
      .and_then(|language| self.text.in_language(language));

    // The project's own path and not the caller's: lookup ignores case, and the caller's spelling may not match the
    // index.
    Some(DialogDescriptor::new(file.get_logical_path(), dialog, text))
  }

  /// Lists every dialog and phrase element a predicate accepts, in file, dialog and document order.
  pub fn list_references(&self, accepts: impl Fn(&DialogElement) -> bool) -> Vec<DialogReferenceDescriptor> {
    let mut references: Vec<DialogReferenceDescriptor> = Vec::new();

    for file in &self.files {
      for dialog in file.get_file().get_dialogs() {
        let describe = |phrase_id: Option<&str>, element: &DialogElement, is_ignored: bool| DialogReferenceDescriptor {
          logical_path: file.get_logical_path().to_owned(),
          dialog_id: dialog.get_id().to_owned(),
          phrase_id: phrase_id.map(str::to_owned),
          element: element.into(),
          is_ignored,
        };

        for element in dialog.get_elements().iter().filter(|element| accepts(element)) {
          references.push(describe(None, element, false));
        }

        let is_entry_read: bool = dialog.is_entry_phrase_revisited();

        for phrase in dialog.get_phrases() {
          let is_entry: bool = dialog
            .get_entry_phrase()
            .is_some_and(|entry| std::ptr::eq(entry, phrase));

          for element in phrase.get_elements().iter().filter(|element| accepts(element)) {
            let is_ignored: bool = is_entry && !is_entry_read && element.get_kind().is_condition();

            references.push(describe(Some(phrase.get_id()), element, is_ignored));
          }
        }
      }
    }

    references
  }

  /// Counts the dialogs of every file.
  pub fn sum_dialogs(&self) -> usize {
    self.files.iter().map(|file| file.get_file().get_dialogs().len()).sum()
  }

  /// Returns whether every file can be written back, false for a project without files.
  pub fn is_editable(&self) -> bool {
    !self.files.is_empty() && self.files.iter().all(DialogProjectFile::is_editable)
  }

  /// Describes the project's index, without the phrases.
  pub fn describe(&self) -> DialogProjectDescriptor {
    let mut files: OrderedMap<String, DialogFileDescriptor> = OrderedMap::default();

    for entry in &self.files {
      files.insert(
        entry.get_logical_path().to_owned(),
        DialogFileDescriptor {
          physical_path: entry.get_physical_path().map(format_portable_path),
          is_editable: entry.is_editable(),
          encoding: String::from(entry.get_file().get_encoding().name()),
          dialogs: entry
            .get_file()
            .get_dialogs()
            .iter()
            .map(DialogSummaryDescriptor::from)
            .collect(),
        },
      );
    }

    DialogProjectDescriptor {
      mode: self.mode,
      roots: self.roots.clone(),
      dialogs_prefix: self.dialogs_prefix.clone(),
      translations_prefix: self.translations_prefix.clone(),
      is_editable: self.is_editable(),
      languages: self.text.get_languages().to_vec(),
      text_keys: self.text.len(),
      files,
      findings: self.findings.clone(),
    }
  }
}
