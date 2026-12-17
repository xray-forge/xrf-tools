use serde::Serialize;
use xrf_ltx::Section;

/// Whether an item's icon may be drawn from a model, and what says how (`inv_icon_render`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemIconRender {
  /// Its configs say nothing, so it is drawn as its category is.
  #[default]
  Category,
  /// As the section `name` says; whether the configs hold it is not looked up.
  Section { name: String },
  /// Never (`none`): it keeps the picture it has.
  Never,
}

impl ItemIconRender {
  const KEY: &'static str = "inv_icon_render";
  const NEVER: &'static str = "none";

  /// What a `section` says of it, an empty value clearing an inherited one.
  pub fn read(section: &Section) -> Self {
    match section.get(Self::KEY).map(str::trim) {
      None | Some("") => Self::Category,
      Some(Self::NEVER) => Self::Never,
      Some(name) => Self::Section {
        name: String::from(name),
      },
    }
  }
}
