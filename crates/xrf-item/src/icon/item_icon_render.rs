use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxSectionRead, fold_section_name};

use crate::item::{ITEM_CATEGORIES, ItemCategory};

/// Model render setting of an item's icon (`inv_icon_render`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemIconRender {
  /// Drawn as its category is, when the key is absent or empty.
  #[default]
  Category,
  /// Drawn as the section `name` says. The name is in lower case, and the section may not exist.
  Section { name: String },
  /// Never drawn from a model (`none`).
  Never,
}

impl ItemIconRender {
  /// Key of the setting in an item's section.
  pub const KEY: &'static str = "inv_icon_render";
  /// Section of per-category defaults, keyed by [`ItemCategory::get_key`] with the values [`Self::KEY`] takes.
  pub const DEFAULTS: &'static str = "inv_icon_render_defaults";
  const NEVER: &'static str = "none";

  /// Reads the setting of `section`; an empty value clears an inherited one.
  pub fn read(section: &impl LtxSectionRead) -> Self {
    section.get(Self::KEY).map_or(Self::Category, Self::parse)
  }

  /// Reads the default of `category` from [`Self::DEFAULTS`]; [`Self::Category`] when the configs set none, so the view
  /// and look defined in code apply.
  pub fn read_category(ltx: &Ltx, category: ItemCategory) -> Self {
    ltx
      .section(Self::DEFAULTS)
      .and_then(|section| section.get(category.get_key()))
      .map_or(Self::Category, Self::parse)
  }

  /// Requires every key of [`Self::DEFAULTS`] to name a category.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first key that names no category.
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

  /// Parses a value of the setting; an empty one means [`Self::Category`].
  pub fn parse(value: &str) -> Self {
    match value.trim() {
      "" => Self::Category,
      Self::NEVER => Self::Never,
      name => Self::Section {
        name: fold_section_name(name).into_owned(),
      },
    }
  }
}
