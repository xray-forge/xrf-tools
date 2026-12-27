use xrf_ltx::{Ltx, LtxSectionRead, Section};
use xrf_math::Vector2d;
use xrf_text::read_engine_integer;

use crate::addon::weapon_addon_keys::WeaponAddonKeys;
use crate::addon::{
  WEAPON_ADDON_KINDS, WeaponAddon, WeaponAddonKind, WeaponAddonSlot, WeaponAddonStatus, WeaponAddons,
};

impl WeaponAddons {
  /// Config offset units per inventory cell: the pixels of a vanilla sheet cell, whatever the sheet's real cell size.
  const OFFSET_UNITS: f32 = 50.0;

  /// Reads the addons of the weapon `section` from a resolved `ltx`.
  ///
  /// An unreadable key is passed to `report` and left out; an unreadable status reads as
  /// [`WeaponAddonStatus::Disabled`].
  pub fn read(ltx: &Ltx, section: &str, report: &mut dyn FnMut(&str, String)) -> Self {
    Self::read_with(&|name| ltx.section(name), section, report)
  }

  /// Reads the addons of the weapon `section` as [`Self::read`] does, from the sections that `find` returns by name.
  pub fn read_with<S: LtxSectionRead>(
    find: &dyn Fn(&str) -> Option<S>,
    section: &str,
    report: &mut dyn FnMut(&str, String),
  ) -> Self {
    let weapon: Option<S> = find(section);
    let weapon: Option<&S> = weapon.as_ref();
    let is_modular: bool = weapon
      .and_then(|weapon| weapon.get_bool("modular_attachments"))
      .unwrap_or(false);

    Self {
      slots: WEAPON_ADDON_KINDS
        .iter()
        .map(|entry| {
          let status: WeaponAddonStatus = Self::read_status(weapon, WeaponAddonKeys::of(entry.kind).status, report);

          let addons: Vec<WeaponAddon> = if status == WeaponAddonStatus::Attachable {
            Self::read_fitting(find, weapon, entry.kind, report)
          } else {
            Vec::new()
          };

          WeaponAddonSlot::new(entry, status, addons, is_modular)
        })
        .collect(),
    }
  }

  /// Reads the addons of `section` as [`Self::read`] does without reporting; `None` when it has no addon status key.
  pub fn read_declared(ltx: &Ltx, section: &str) -> Option<Self> {
    let weapon: &Section = ltx.section(section)?;

    WEAPON_ADDON_KINDS
      .iter()
      .any(|entry| weapon.get(WeaponAddonKeys::of(entry.kind).status).is_some())
      .then(|| Self::read(ltx, section, &mut |_, _| {}))
  }

  fn read_status(
    weapon: Option<&impl LtxSectionRead>,
    key: &str,
    report: &mut dyn FnMut(&str, String),
  ) -> WeaponAddonStatus {
    let number: Option<i32> = Self::read_number(weapon, key, report);

    number
      .and_then(|number| {
        let status: Option<WeaponAddonStatus> = WeaponAddonStatus::from_number(number);

        if status.is_none() {
          report(key, format!("{number} is no addon status: give 0, 1 or 2"));
        }

        status
      })
      .unwrap_or_default()
  }

  /// Reads the items that fit an attachable kind: the weapon's own, or one scope per section in `scopes_sect`.
  fn read_fitting<S: LtxSectionRead>(
    find: &dyn Fn(&str) -> Option<S>,
    weapon: Option<&S>,
    kind: WeaponAddonKind,
    report: &mut dyn FnMut(&str, String),
  ) -> Vec<WeaponAddon> {
    let listed: Option<&str> = weapon
      .filter(|_| kind == WeaponAddonKind::Scope)
      .and_then(|weapon| weapon.get("scopes_sect"));

    match listed {
      Some(names) => names
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .filter_map(|name| {
          Self::read_addon(find(name).as_ref(), kind, &mut |key, problem| {
            report(key, format!("of [{name}] {problem}"));
          })
        })
        .collect(),
      None => Self::read_addon(weapon, kind, report).into_iter().collect(),
    }
  }

  fn read_addon(
    holder: Option<&impl LtxSectionRead>,
    kind: WeaponAddonKind,
    report: &mut dyn FnMut(&str, String),
  ) -> Option<WeaponAddon> {
    let keys: WeaponAddonKeys = WeaponAddonKeys::of(kind);

    Some(WeaponAddon {
      section: Self::read_text(holder, keys.name, report).map(String::from)?,
      offset: Vector2d::new(
        Self::read_number(holder, keys.x, report)? as f32 / Self::OFFSET_UNITS,
        Self::read_number(holder, keys.y, report)? as f32 / Self::OFFSET_UNITS,
      ),
    })
  }

  fn read_number(holder: Option<&impl LtxSectionRead>, key: &str, report: &mut dyn FnMut(&str, String)) -> Option<i32> {
    let text: &str = Self::read_text(holder, key, report)?;
    let unsigned: &str = text.strip_prefix(['-', '+']).unwrap_or(text);

    if !unsigned.starts_with(|character: char| character.is_ascii_digit()) {
      report(key, format!("'{text}' is no whole number"));

      return None;
    }

    Some(read_engine_integer(text))
  }

  fn read_text<'a>(
    holder: Option<&'a impl LtxSectionRead>,
    key: &str,
    report: &mut dyn FnMut(&str, String),
  ) -> Option<&'a str> {
    let text: Option<&str> = holder
      .and_then(|holder| holder.get(key))
      .map(str::trim)
      .filter(|text| !text.is_empty());

    if text.is_none() {
      report(key, String::from("is missing"));
    }

    text
  }
}
