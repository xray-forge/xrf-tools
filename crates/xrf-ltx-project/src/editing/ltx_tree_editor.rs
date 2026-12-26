use xrf_collections::{HashMap, OrderedMap};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxResolution, LtxSourceEditor, fold_section_name};
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayLogicalPath, XraySearch, XrayTransaction};

/// Editor of a resolved config tree that changes each section in the file declaring it.
///
/// All changed files go into one transaction, untouched lines stay as written, and a file whose text ends up unchanged
/// is left out. The given resolution does not reflect the changes.
///
/// It edits standard LTX only: under DLTX a field may be written in several files, and the configs do not tell which
/// one should take a change.
#[derive(Clone, Debug)]
pub struct LtxTreeEditor<'a> {
  configs: &'a LtxResolution,
  search: &'a XraySearch,
  /// Opened files, each with its text as read.
  files: OrderedMap<XrayLogicalPath, (String, LtxSourceEditor)>,
  /// Files that sections added here were put in, by folded section name.
  added: HashMap<String, XrayLogicalPath>,
}

impl<'a> LtxTreeEditor<'a> {
  const ENCODING: XrayEncoding = XrayEncoding::WINDOWS_1251;

  /// Creates an editor of the files in `search` that `configs` were resolved from.
  ///
  /// # Errors
  ///
  /// Returns an error when `configs` have no field origins, or were resolved under DLTX.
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

  /// Returns the configs as they were resolved, before any change made here.
  pub fn get_configs(&self) -> &'a LtxResolution {
    self.configs
  }

  /// Sets the field `key` of `section` in the file declaring it.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when no file declares `section`, its file cannot be edited, or the line
  /// would not read back as `key` set to `value`.
  pub fn set(&mut self, section: &str, key: &str, value: &str) -> XrfResult {
    self.open(self.require_declaring(section)?)?.set(section, key, value)
  }

  /// Makes `fields` the only fields of `section`, in the file declaring it.
  ///
  /// A section that no file declares is added at the end of the file declaring `beside`.
  ///
  /// # Errors
  ///
  /// Returns an error for the same reasons as [`Self::set`], with `beside` required when no file declares `section`.
  pub fn set_section(&mut self, section: &str, beside: &str, fields: &[(String, String)]) -> XrfResult {
    if let Some(path) = self.find_declaring(section)? {
      return self.open(path)?.set_section(section, fields);
    }

    let path: XrayLogicalPath = self.require_declaring(beside)?;

    self.open(path.clone())?.set_section(section, fields)?;
    self.added.insert(fold_section_name(section).into_owned(), path);

    Ok(())
  }

  /// Returns the changed files, in the order they were first opened.
  pub fn list_files(&self) -> impl Iterator<Item = &XrayLogicalPath> {
    self.iter_changed().map(|(path, _)| path)
  }

  /// Creates the transaction that commits every change at once.
  ///
  /// The commit is refused when a changed file is archived, or when the search records its reads and a file it read has
  /// changed since.
  ///
  /// # Errors
  ///
  /// Returns an error when a changed file has a character outside Windows-1251.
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

  /// Iterates over the files whose text differs from what was read.
  fn iter_changed(&self) -> impl Iterator<Item = (&XrayLogicalPath, &LtxSourceEditor)> {
    self
      .files
      .iter()
      .filter(|(_, (read, file))| !file.is_text(read))
      .map(|(path, (_, file))| (path, file))
  }

  /// Returns the file declaring `section`, in the resolved configs or added here, or `None` when neither has it.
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

  /// Returns the file declaring `section`, or an error when none does.
  fn require_declaring(&self, section: &str) -> XrfResult<XrayLogicalPath> {
    self
      .find_declaring(section)?
      .ok_or_else(|| Self::new_undeclared_error(section))
  }

  fn new_undeclared_error(section: &str) -> XrfError {
    XrfError::not_found(format!("No file is known to declare [{section}]"))
  }

  /// Returns the editor of the file at `path`, reading it on first use.
  fn open(&mut self, path: XrayLogicalPath) -> XrfResult<&mut LtxSourceEditor> {
    if !self.files.contains_key(&path) {
      let text: String = self.read(&path)?;
      let file: LtxSourceEditor = LtxSourceEditor::new(&text)?;

      self.files.insert(path.clone(), (text, file));
    }

    Ok(&mut self.files[&path].1)
  }

  /// Reads the text of the file at `path`, refusing one that would not encode back to the same bytes.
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
