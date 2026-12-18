use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, Section, fold_section_name};

use crate::item::{ITEM_CATEGORIES, ItemCategory};

/// Whether an item's icon may be drawn from a model, and what says how (`inv_icon_render`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemIconRender {
  /// Its configs say nothing, so it is drawn as its category is.
  #[default]
  Category,
  /// As the section `name` says, spelled in lower case as section names are kept; whether the configs hold it is not
  /// looked up.
  Section { name: String },
  /// Never (`none`): it keeps the picture it has.
  Never,
}

impl ItemIconRender {
  /// The key an item's section says it by.
  pub const KEY: &'static str = "inv_icon_render";
  /// The section naming, per category, the section its items are drawn by where they name none themselves: keyed by
  /// [`ItemCategory::get_key`], valued as [`Self::KEY`] is.
  pub const DEFAULTS: &'static str = "inv_icon_render_defaults";
  const NEVER: &'static str = "none";

  /// What a `section` says of it, an empty value clearing an inherited one.
  pub fn read(section: &Section) -> Self {
    Self::parse(section.get(Self::KEY))
  }

  /// What the configs `ltx` say an item of `category` is drawn by where the item says nothing itself: the key its
  /// [`ItemCategory::get_key`] names in [`Self::DEFAULTS`], or [`Self::Category`], its view and look in code.
  pub fn read_category(ltx: &Ltx, category: ItemCategory) -> Self {
    Self::parse(
      ltx
        .section(Self::DEFAULTS)
        .and_then(|section| section.get(category.get_key())),
    )
  }

  /// Requires each key of the configs' [`Self::DEFAULTS`] to name a category.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first key that names none.
  pub fn require_defaults(ltx: &Ltx) -> XrfResult {
    let Some(section) = ltx.section(Self::DEFAULTS) else {
      return Ok(());
    };

    match section
      .iter()
      .map(|(key, _)| key)
      .filter(|key| !key.starts_with('$'))
      .find(|key| !ITEM_CATEGORIES.iter().any(|entry| entry.category.get_key() == *key))
    {
      Some(key) => Err(XrfError::invalid(format!(
        "[{}] names '{key}', which is no category of items",
        Self::DEFAULTS
      ))),
      None => Ok(()),
    }
  }

  /// What a value of it says, none and an empty one alike leaving it to the category.
  fn parse(value: Option<&str>) -> Self {
    match value.map(str::trim) {
      None | Some("") => Self::Category,
      Some(Self::NEVER) => Self::Never,
      Some(name) => Self::Section {
        name: fold_section_name(name).into_owned(),
      },
    }
  }
}
