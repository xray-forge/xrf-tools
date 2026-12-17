use xrf_ltx::{Ltx, Section};
use xrf_math::Vector2d;
use xrf_text::read_engine_integer;

use crate::addon::{
  WEAPON_ADDON_KINDS, WeaponAddon, WeaponAddonBone, WeaponAddonKind, WeaponAddonKindEntry, WeaponAddonSlot,
  WeaponAddonStatus, WeaponAddons,
};

impl WeaponAddons {
  /// The bones a modular weapon shows without a scope, such as its iron sights, and with one, such as its mount.
  const SCOPED_HIDE_BONE: &'static str = "wpn_scoped_hide";
  const SCOPED_UNHIDE_BONE: &'static str = "wpn_scoped_unhide";

  /// What a config counts an addon's offset in: fiftieths of a cell, the pixels of the sheets it was written for, which
  /// stay so whatever a sheet's pixels are.
  const OFFSET_UNITS: f32 = 50.0;

  /// Reads the addons of the weapon `section` of a resolved `ltx`. What cannot be read is told to `report` by its key
  /// and left out, a status as [`WeaponAddonStatus::Disabled`].
  pub fn read(ltx: &Ltx, section: &str, report: &mut dyn FnMut(&str, String)) -> Self {
    let weapon: Option<&Section> = ltx.section(section);
    let is_modular: bool = weapon
      .and_then(|weapon| weapon.get_bool("modular_attachments"))
      .unwrap_or(false);

    Self {
      slots: WEAPON_ADDON_KINDS
        .iter()
        .map(|entry| {
          let [status_key, ..]: [&str; 4] = Self::get_keys(entry.kind);
          let status: WeaponAddonStatus = Self::read_status(weapon, status_key, report);

          WeaponAddonSlot {
            kind: entry.kind,
            status,
            addons: if status == WeaponAddonStatus::Attachable {
              Self::read_fitting((ltx, weapon), entry.kind, report)
            } else {
              Vec::new()
            },
            bones: Self::list_slot_bones(entry, status, is_modular),
          }
        })
        .collect(),
    }
  }

  /// The addons of `section` where it declares any, for a reader of every item, which are mostly no weapons. What
  /// cannot be read is left out as [`Self::read`] leaves it.
  pub fn read_declared(ltx: &Ltx, section: &str) -> Option<Self> {
    let weapon: &Section = ltx.section(section)?;

    WEAPON_ADDON_KINDS
      .iter()
      .any(|entry| {
        let [status_key, ..]: [&str; 4] = Self::get_keys(entry.kind);

        weapon.get(status_key).is_some()
      })
      .then(|| Self::read(ltx, section, &mut |_, _| {}))
  }

  /// A kind's keys: its status, then what fits and the two of where its icon lies.
  fn get_keys(kind: WeaponAddonKind) -> [&'static str; 4] {
    match kind {
      WeaponAddonKind::Scope => ["scope_status", "scope_name", "scope_x", "scope_y"],
      WeaponAddonKind::Silencer => ["silencer_status", "silencer_name", "silencer_x", "silencer_y"],
      WeaponAddonKind::GrenadeLauncher => [
        "grenade_launcher_status",
        "grenade_launcher_name",
        "grenade_launcher_x",
        "grenade_launcher_y",
      ],
    }
  }

  fn read_status(weapon: Option<&Section>, key: &str, report: &mut dyn FnMut(&str, String)) -> WeaponAddonStatus {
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

  /// The items that fit an attachable kind: a weapon's one, or a scope for every section `scopes_sect` lists.
  fn read_fitting(
    (ltx, weapon): (&Ltx, Option<&Section>),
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
          Self::read_addon(ltx.section(name), kind, &mut |key, problem| {
            report(key, format!("of [{name}] {problem}"));
          })
        })
        .collect(),
      None => Self::read_addon(weapon, kind, report).into_iter().collect(),
    }
  }

  fn read_addon(
    holder: Option<&Section>,
    kind: WeaponAddonKind,
    report: &mut dyn FnMut(&str, String),
  ) -> Option<WeaponAddon> {
    let [_, name, x, y]: [&str; 4] = Self::get_keys(kind);

    Some(WeaponAddon {
      section: Self::read_text(holder, name, report).map(String::from)?,
      offset: Vector2d::new(
        Self::read_number(holder, x, report)? as f32 / Self::OFFSET_UNITS,
        Self::read_number(holder, y, report)? as f32 / Self::OFFSET_UNITS,
      ),
    })
  }

  fn read_number(holder: Option<&Section>, key: &str, report: &mut dyn FnMut(&str, String)) -> Option<i32> {
    let text: &str = Self::read_text(holder, key, report)?;
    let unsigned: &str = text.strip_prefix(['-', '+']).unwrap_or(text);

    if !unsigned.starts_with(|character: char| character.is_ascii_digit()) {
      report(key, format!("'{text}' is no whole number"));

      return None;
    }

    Some(read_engine_integer(text))
  }

  fn read_text<'a>(holder: Option<&'a Section>, key: &str, report: &mut dyn FnMut(&str, String)) -> Option<&'a str> {
    let text: Option<&str> = holder
      .and_then(|holder| holder.get(key))
      .map(str::trim)
      .filter(|text| !text.is_empty());

    if text.is_none() {
      report(key, String::from("is missing"));
    }

    text
  }

  /// The bones a slot shows or hides. A modular weapon's scope draws as a model of its own over the scope bone, and an
  /// attachable one swaps the scoped pair.
  fn list_slot_bones(
    entry: &WeaponAddonKindEntry,
    status: WeaponAddonStatus,
    is_modular: bool,
  ) -> Vec<WeaponAddonBone> {
    let is_own_model: bool = is_modular && entry.kind == WeaponAddonKind::Scope;
    let mut bones: Vec<WeaponAddonBone> = entry
      .bones
      .iter()
      .map(|name| WeaponAddonBone {
        name,
        is_shown_fitted: !is_own_model,
        is_shown_bare: false,
      })
      .collect();

    if is_own_model && status == WeaponAddonStatus::Attachable {
      bones.extend([
        WeaponAddonBone {
          name: Self::SCOPED_HIDE_BONE,
          is_shown_fitted: false,
          is_shown_bare: true,
        },
        WeaponAddonBone {
          name: Self::SCOPED_UNHIDE_BONE,
          is_shown_fitted: true,
          is_shown_bare: false,
        },
      ]);
    }

    bones
  }
}
