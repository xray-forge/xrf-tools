use xrf_collections::OrderedMap;
use xrf_error::{XrfError, XrfResult};
use xrf_item::{Item, ItemIconRender, ItemList};
use xrf_ltx::{LtxFieldOrigin, LtxResolution, LtxSourceEditor, Section};
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayLogicalPath, XraySearch, XrayTransaction};

use crate::settings::IconRenderConfig;

/// Writing how one item's icon is drawn into the configs of its tree: a section saying it, and the item naming that
/// section, every other line of the files as it was.
///
/// The section is the one the item names already where no other item is drawn by it, else one of the item's own beside
/// it, so an item is never changed with another.
#[derive(Clone, Debug)]
pub struct ItemRenderEdit {
  /// The section saying how it is drawn.
  pub section: String,
  /// The file that section is in.
  pub path: XrayLogicalPath,
  /// What commits it, refused where a file it writes is archived.
  pub transaction: XrayTransaction,
}

impl ItemRenderEdit {
  /// Plans drawing the item `name` as `render` says, in the configs among `search` that `configs` were resolved from
  /// with where each field was written ([`ItemList::explain_configs`]).
  ///
  /// # Errors
  ///
  /// Returns an error when there is no such item, when a file to write cannot be read or holds what would not be
  /// written back as it is, and when the section the item's own would be is of something else.
  pub fn plan(configs: &LtxResolution, search: &XraySearch, name: &str, render: &IconRenderConfig) -> XrfResult<Self> {
    let list: ItemList = ItemList::of_configs(&configs.ltx, search)?;
    let item: &Item = list.require(name)?;
    let section: String = match &item.icon_render {
      ItemIconRender::Section { name } if Self::is_own(configs, &list, item, name) => name.clone(),
      _ => format!("icon_{}", item.section),
    };
    let item_path: XrayLogicalPath = Self::locate(configs, &item.section)?;
    let path: XrayLogicalPath = match configs.ltx.section(&section) {
      Some(held) => {
        Self::require_replaceable(configs, held, &section, render)?;
        Self::locate(configs, &section)?
      }
      None => item_path.clone(),
    };
    let mut files: OrderedMap<XrayLogicalPath, LtxSourceEditor> = OrderedMap::default();

    for path in [&item_path, &path] {
      if !files.contains_key(path) {
        files.insert(path.clone(), Self::read(search, path)?);
      }
    }

    files[&item_path].set(&item.section, ItemIconRender::KEY, &section)?;
    files[&path].set_section(&section, &render.list_fields())?;

    Ok(Self {
      transaction: files.into_iter().try_fold(
        XrayTransaction::new(search).with_write_in_place(),
        |transaction, (path, file)| -> XrfResult<XrayTransaction> {
          transaction.with_write(path.as_str(), XrayEncoding::WINDOWS_1251.encode_owned(file.get_text())?)
        },
      )?,
      section,
      path,
    })
  }

  /// Whether the section `render` draws `item` alone, or with it only those that inherit its naming it, and says all it
  /// says itself.
  fn is_own(configs: &LtxResolution, list: &ItemList, item: &Item, render: &str) -> bool {
    Self::is_whole(configs, render)
      && list
        .items
        .iter()
        .filter(|other| matches!(&other.icon_render, ItemIconRender::Section { name } if name == render))
        .all(|other| {
          let writer: &str = configs
            .get_origin(&other.section, ItemIconRender::KEY)
            .and_then(LtxFieldOrigin::get_inherited_from)
            .unwrap_or(&other.section);

          writer == item.section
        })
  }

  /// Requires `held`, a section named `name` already, to be one an icon is drawn by and to say all it says itself, so
  /// making it say what `render` does loses nothing else and is read back whole.
  fn require_replaceable(configs: &LtxResolution, held: &Section, name: &str, render: &IconRenderConfig) -> XrfResult {
    if !Self::is_whole(configs, name) {
      return Err(XrfError::invalid(format!(
        "[{name}] inherits how it draws an icon, so it is left to be changed by hand"
      )));
    }

    render
      .clone()
      .apply(held.iter().filter(|(key, _)| !key.starts_with('$')))
      .map_err(|refusal| XrfError::invalid(format!("[{name}] is there already and draws no icon: {refusal}")))
  }

  /// Whether `section` writes every field it holds itself, inheriting none.
  fn is_whole(configs: &LtxResolution, section: &str) -> bool {
    !configs
      .provenance
      .iter_section(section)
      .any(|(_, origin)| origin.is_inherited())
  }

  /// The file declaring `section`.
  fn locate(configs: &LtxResolution, section: &str) -> XrfResult<XrayLogicalPath> {
    configs
      .ltx
      .section(section)
      .and_then(Section::get_origin)
      .ok_or_else(|| XrfError::not_found(format!("No file is known to declare [{section}]")))
      .and_then(XrayLogicalPath::new)
  }

  fn read(search: &XraySearch, path: &XrayLogicalPath) -> XrfResult<LtxSourceEditor> {
    let bytes: Vec<u8> = search.read(path.as_str())?;
    let text: String = XrayEncoding::WINDOWS_1251.decode(&bytes)?;

    if XrayEncoding::WINDOWS_1251.encode(&text)? != bytes {
      return Err(XrfError::invalid(format!(
        "'{path}' is not written in {}, so it is left to be changed by hand",
        XrayEncoding::WINDOWS_1251.name()
      )));
    }

    LtxSourceEditor::new(&text)
  }
}
