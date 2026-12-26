use serde::Serialize;
use xrf_ltx::{Ltx, Section};
use xrf_vfs::{XrayAssetType, XrayLogicalPath};
use xrf_weapon::WeaponAddons;

use crate::icon::{ItemIcon, ItemIconRender};
use crate::item::ItemCategory;

/// Inventory item as its config section describes it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
  pub section: String,
  pub category: ItemCategory,
  pub icon: ItemIcon,
  /// World model the section names; the tree may not hold it.
  pub visual: Option<XrayLogicalPath>,
  /// Model render setting of the icon.
  pub icon_render: ItemIconRender,
  /// Addons a weapon takes; `None` for an item that is not a weapon.
  pub addons: Option<WeaponAddons>,
  /// Colour of the light the item gives off (`trail_light_color`), as artefacts do.
  pub light_color: Option<[f32; 3]>,
}

impl Item {
  /// Reads every item with an icon from a resolved `ltx`, in declaration order, with `has_file` telling which files the
  /// tree holds.
  pub fn read_all(ltx: &Ltx, has_file: &dyn Fn(&XrayLogicalPath) -> bool) -> Vec<Self> {
    ltx
      .iter()
      .filter_map(|(name, _)| Self::read(ltx, name, has_file))
      .collect()
  }

  /// Reads the item of the section `name` from a resolved `ltx`; `None` for a section without an icon.
  ///
  /// Having an icon is enough: in shipped configs, every section placed on the sheet resolves a `class` or a `$spawn`.
  pub fn read(ltx: &Ltx, name: &str, has_file: &dyn Fn(&XrayLogicalPath) -> bool) -> Option<Self> {
    let section: &Section = ltx.section(name)?;
    // Read first, since most sections have no icon and need nothing else read.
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

  /// Returns the logical path of the model `visual` names, which the tree may not hold; `None` for an empty name.
  pub fn locate_visual(visual: &str) -> Option<XrayLogicalPath> {
    Some(visual.trim())
      .filter(|visual| !visual.is_empty())
      .and_then(|visual| XrayAssetType::Ogf.get_rules()?.locate(visual).ok())
  }

  /// Reads the colour of the item's light (`trail_light_color`).
  fn read_light_color(section: &Section) -> Option<[f32; 3]> {
    section.get("trail_light_color").and_then(Self::read_color)
  }

  /// Parses a colour of three comma-separated numbers; `None` for anything else.
  fn read_color(value: &str) -> Option<[f32; 3]> {
    let mut channels = value.split(',').map(|channel| channel.trim().parse::<f32>().ok());
    let color: [f32; 3] = [channels.next()??, channels.next()??, channels.next()??];

    channels.next().is_none().then_some(color)
  }
}
