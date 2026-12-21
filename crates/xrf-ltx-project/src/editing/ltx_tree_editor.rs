use xrf_collections::{HashMap, OrderedMap};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxResolution, LtxSourceEditor, fold_section_name};
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayLogicalPath, XraySearch, XrayTransaction};

/// Changes sections of a resolved tree of configs, each in the file declaring it, and hands every changed file over as
/// one transaction; every line not asked to change stays as it was, and a file that reads as it did is not written. What
/// it wrote is not in the resolution it was given.
///
/// It edits standard LTX alone: under DLTX a field may be written in several files, and which of them should take a
/// change is not told by the configs.
#[derive(Clone, Debug)]
pub struct LtxTreeEditor<'a> {
  configs: &'a LtxResolution,
  search: &'a XraySearch,
  /// Each file opened, with its text as read.
  files: OrderedMap<XrayLogicalPath, (String, LtxSourceEditor)>,
  /// The file each section added here was put in, by folded name.
  added: HashMap<String, XrayLogicalPath>,
}

impl<'a> LtxTreeEditor<'a> {
  const ENCODING: XrayEncoding = XrayEncoding::WINDOWS_1251;

  /// Edits the files `configs` were resolved from among those of `search`.
  ///
  /// # Errors
  ///
  /// Returns an error when `configs` do not say where each field comes from, or were resolved under DLTX.
  pub fn new(configs: &'a LtxResolution, search: &'a XraySearch) -> XrfResult<Self> {
    if configs.provenance.is_empty() {
      return Err(XrfError::invalid(
        "The configs were read without where each field comes from, so no line can be chosen to change",
      ));
    }

    if configs.provenance.is_ranked() {
      return Err(XrfError::invalid(
        "The configs are patched by DLTX files, where changing them in place is not supported",
      ));
    }

    Ok(Self {
      configs,
      search,
      files: OrderedMap::default(),
      added: HashMap::default(),
    })
  }

  /// The configs as they were resolved, before any change made here.
  pub fn get_configs(&self) -> &'a LtxResolution {
    self.configs
  }

  /// Writes `value` as the field `key` of `section`, in the file declaring it.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when no file declares `section`, its file is not one that can be edited, or
  /// the line would not read back as `key` set to `value`.
  pub fn set(&mut self, section: &str, key: &str, value: &str) -> XrfResult {
    self.open(self.require_declaring(section)?)?.set(section, key, value)
  }

  /// Makes `fields` the only ones of `section`, in the file declaring it, or of a new one at the end of the file that
  /// declares `beside`.
  ///
  /// # Errors
  ///
  /// As [`Self::set`].
  pub fn set_section(&mut self, section: &str, beside: &str, fields: &[(String, String)]) -> XrfResult {
    if let Some(path) = self.find_declaring(section)? {
      return self.open(path)?.set_section(section, fields);
    }

    let path: XrayLogicalPath = self.require_declaring(beside)?;

    self.open(path.clone())?.set_section(section, fields)?;
    self.added.insert(fold_section_name(section).into_owned(), path);

    Ok(())
  }

  /// The files changed, in the order they were.
  pub fn list_files(&self) -> impl Iterator<Item = &XrayLogicalPath> {
    self.iter_changed().map(|(path, _)| path)
  }

  /// What commits every change at once: refused where a file it writes is archived, or where the search records what is
  /// read of it and any of that has moved.
  ///
  /// # Errors
  ///
  /// Returns an error when a changed file holds a character its encoding has not.
  pub fn into_transaction(self) -> XrfResult<XrayTransaction> {
    let transaction: XrayTransaction = XrayTransaction::new(self.search).with_write_in_place();
    let transaction: XrayTransaction = match self.search.get_record() {
      Some(record) => transaction.with_expected(record),
      None => transaction,
    };

    self.iter_changed().try_fold(transaction, |transaction, (path, file)| {
      transaction.with_write(path.as_str(), Self::ENCODING.encode_owned(file.get_text())?)
    })
  }

  /// Each file whose text is not what was read.
  fn iter_changed(&self) -> impl Iterator<Item = (&XrayLogicalPath, &LtxSourceEditor)> {
    self
      .files
      .iter()
      .filter(|(_, (read, file))| !file.is_text(read))
      .map(|(path, (_, file))| (path, file))
  }

  /// The file declaring `section`, as the configs were resolved or since it was added here; none where neither has it.
  fn find_declaring(&self, section: &str) -> XrfResult<Option<XrayLogicalPath>> {
    match self.configs.ltx.section(section) {
      Some(held) => held
        .get_origin()
        .ok_or_else(|| Self::new_undeclared_error(section))
        .and_then(XrayLogicalPath::new)
        .map(Some),
      None => Ok(self.added.get(&*fold_section_name(section)).cloned()),
    }
  }

  /// The file declaring `section`, which one has to.
  fn require_declaring(&self, section: &str) -> XrfResult<XrayLogicalPath> {
    self
      .find_declaring(section)?
      .ok_or_else(|| Self::new_undeclared_error(section))
  }

  fn new_undeclared_error(section: &str) -> XrfError {
    XrfError::not_found(format!("No file is known to declare [{section}]"))
  }

  /// The file at `path`, read where no change was made to it yet.
  fn open(&mut self, path: XrayLogicalPath) -> XrfResult<&mut LtxSourceEditor> {
    if !self.files.contains_key(&path) {
      let text: String = self.read(&path)?;
      let file: LtxSourceEditor = LtxSourceEditor::new(&text)?;

      self.files.insert(path.clone(), (text, file));
    }

    Ok(&mut self.files[&path].1)
  }

  /// The text of the file at `path`, which has to read back as the same bytes.
  fn read(&self, path: &XrayLogicalPath) -> XrfResult<String> {
    let bytes: Vec<u8> = self.search.read(path.as_str())?;
    let text: String = Self::ENCODING.decode(&bytes)?;

    if Self::ENCODING.encode(&text)? != bytes {
      return Err(XrfError::invalid(format!(
        "'{path}' is not written in {}, so it is left to be changed by hand",
        Self::ENCODING.name()
      )));
    }

    Ok(text)
  }
}
