use serde::Serialize;
use xrf_ltx::{Ltx, Section};
use xrf_vfs::{XrayAssetType, XrayLogicalPath};
use xrf_weapon::WeaponAddons;

use crate::icon::{ItemIcon, ItemIconRender};
use crate::item::ItemCategory;

/// An inventory item as its section describes it to whoever shows it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
  pub section: String,
  pub category: ItemCategory,
  pub icon: ItemIcon,
  /// The model it lies in the world as, where it names one; whether a tree holds it is not looked up.
  pub visual: Option<XrayLogicalPath>,
  /// Whether its icon may be drawn from a model, and what says how.
  pub icon_render: ItemIconRender,
  /// The addons a weapon takes; none for an item that is no weapon.
  pub addons: Option<WeaponAddons>,
  /// The colour of the light it gives off, where its section names one (`trail_light_color`), as an artefact's does.
  pub light_color: Option<[f32; 3]>,
}

impl Item {
  /// Every item with an icon of a resolved `ltx`, in the order it declares them. `has_file` says which files the tree
  /// holds.
  pub fn read_all(ltx: &Ltx, has_file: &dyn Fn(&XrayLogicalPath) -> bool) -> Vec<Self> {
    ltx
      .iter()
      .filter_map(|(name, _)| Self::read(ltx, name, has_file))
      .collect()
  }

  /// The item the section `name` of a resolved `ltx` describes, or `None` for a section with no icon.
  ///
  /// The icon alone is enough: in shipped configs every section placed on the sheet resolves a `class` or a `$spawn`
  /// somewhere in its chain.
  pub fn read(ltx: &Ltx, name: &str, has_file: &dyn Fn(&XrayLogicalPath) -> bool) -> Option<Self> {
    let section: &Section = ltx.section(name)?;
    // First, as most sections of a tree have none and nothing else is read of them.
    let icon: ItemIcon = ItemIcon::read(name, section, has_file)?;

    Some(Self {
      section: String::from(name),
      category: ItemCategory::of_section(section),
      icon,
      visual: section.get("visual").and_then(Self::locate_visual),
      icon_render: ItemIconRender::read(section),
      addons: WeaponAddons::read_declared(ltx, name),
      light_color: Self::read_light_color(section),
    })
  }

  /// The model `visual` names, whether a tree holds it or not; `None` for an empty name.
  pub fn locate_visual(visual: &str) -> Option<XrayLogicalPath> {
    Some(visual.trim())
      .filter(|visual| !visual.is_empty())
      .and_then(|visual| XrayAssetType::Ogf.get_rules()?.locate(visual).ok())
  }

  /// The colour of the light an item of `section` gives off (`trail_light_color`).
  pub fn read_light_color(section: &Section) -> Option<[f32; 3]> {
    section.get("trail_light_color").and_then(Self::read_color)
  }

  /// A colour written as three numbers apart by commas; `None` for anything else.
  fn read_color(value: &str) -> Option<[f32; 3]> {
    let mut channels = value.split(',').map(|channel| channel.trim().parse::<f32>().ok());
    let color: [f32; 3] = [channels.next()??, channels.next()??, channels.next()??];

    channels.next().is_none().then_some(color)
  }
}
