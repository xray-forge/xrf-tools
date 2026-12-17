use xrf_ltx::Ltx;
use xrf_math::Vector2d;

use crate::addon::{
  WeaponAddon, WeaponAddonKind, WeaponAddonSlot, WeaponAddonStatus, WeaponAddons, WeaponBoneVisibility,
};

/// A rifle taking either of two scopes and a silencer, with a launcher built in.
const RIFLE: &str = "\
[wpn_rifle]
scope_status = 2
scopes_sect = scope_rifle, scope_night_rifle
silencer_status = 2
silencer_name = wpn_addon_silencer
silencer_x = 227
silencer_y = 12
grenade_launcher_status = 1

[scope_rifle]
scope_name = wpn_addon_scope
scope_x = 47
scope_y = 0

[scope_night_rifle]
scope_name = wpn_addon_scope_night
scope_x = 40
scope_y = -2
";

fn parse(text: &str) -> Ltx {
  Ltx::read_from_str(text).expect("test LTX is valid")
}

/// The addons of a section, and what it was told could not be read.
fn read(text: &str, section: &str) -> (WeaponAddons, Vec<String>) {
  let mut problems: Vec<String> = Vec::new();
  let addons: WeaponAddons = WeaponAddons::read(&parse(text), section, &mut |key, problem| {
    problems.push(format!("{key} {problem}"));
  });

  (addons, problems)
}

/// An addon placed at `x`, `y` fiftieths of a cell.
fn addon(section: &str, x: i16, y: i16) -> WeaponAddon {
  WeaponAddon {
    section: String::from(section),
    offset: Vector2d::new(f32::from(x) / 50.0, f32::from(y) / 50.0),
  }
}

fn list_shown(addons: &WeaponAddons, attached: &[WeaponAddonKind]) -> Vec<(&'static str, bool)> {
  addons
    .list_bones(|kind| attached.contains(&kind))
    .into_iter()
    .map(|WeaponBoneVisibility { bone, is_visible }| (bone, is_visible))
    .collect()
}

#[test]
fn reads_what_fits_each_attachable_kind() {
  let (WeaponAddons { slots }, problems): (WeaponAddons, Vec<String>) = read(RIFLE, "wpn_rifle");
  let [scope, silencer, launcher]: &[WeaponAddonSlot; 3] = slots.as_array().expect("one of every kind");

  assert_eq!(problems, Vec::<String>::new());
  assert_eq!(
    scope.addons,
    [addon("wpn_addon_scope", 47, 0), addon("wpn_addon_scope_night", 40, -2)]
  );
  assert_eq!(silencer.addons, [addon("wpn_addon_silencer", 227, 12)]);
  assert_eq!(launcher.status, WeaponAddonStatus::Permanent);
  assert_eq!(launcher.addons, []);
}

#[test]
fn takes_the_one_scope_a_weapon_names_itself_without_a_list() {
  let (addons, _): (WeaponAddons, Vec<String>) = read(
    "[wpn_old]\nscope_status = 2\nscope_name = wpn_addon_scope\nscope_x = 5\nscope_y = 6\n",
    "wpn_old",
  );

  assert_eq!(addons.slots[0].addons, [addon("wpn_addon_scope", 5, 6)]);
}

#[test]
fn shows_the_bones_of_the_addons_fitted() {
  let (rifle, _): (WeaponAddons, Vec<String>) = read(RIFLE, "wpn_rifle");

  assert_eq!(
    list_shown(&rifle, &[]),
    [
      ("wpn_scope", false),
      ("wpn_silencer", false),
      ("wpn_launcher", true),
      ("wpn_grenade_launcher", true)
    ]
  );
  assert_eq!(
    list_shown(&rifle, &[WeaponAddonKind::Scope])[..2],
    [("wpn_scope", true), ("wpn_silencer", false)]
  );
}

#[test]
fn swaps_a_modular_weapons_scoped_pair_under_a_scope_drawn_on_its_own() {
  let (modular, _): (WeaponAddons, Vec<String>) = read(
    &RIFLE.replace("scope_status = 2", "scope_status = 2\nmodular_attachments = true"),
    "wpn_rifle",
  );
  let (fixed, _): (WeaponAddons, Vec<String>) =
    read("[wpn_fixed]\nscope_status = 1\nmodular_attachments = on\n", "wpn_fixed");

  assert_eq!(
    list_shown(&modular, &[])[..3],
    [
      ("wpn_scope", false),
      ("wpn_scoped_hide", true),
      ("wpn_scoped_unhide", false)
    ]
  );
  assert_eq!(
    list_shown(&modular, &[WeaponAddonKind::Scope])[..3],
    [
      ("wpn_scope", false),
      ("wpn_scoped_hide", false),
      ("wpn_scoped_unhide", true)
    ]
  );
  assert_eq!(
    list_shown(&fixed, &[])[..2],
    [("wpn_scope", false), ("wpn_silencer", false)]
  );
}

#[test]
fn tells_what_it_cannot_read_and_goes_on() {
  let (addons, problems): (WeaponAddons, Vec<String>) = read(
    "[wpn_bad]\nscope_status = 2\nscopes_sect = gone\nsilencer_status = 5\ngrenade_launcher_status = some\n",
    "wpn_bad",
  );

  assert_eq!(
    problems,
    [
      "scope_name of [gone] is missing",
      "silencer_status 5 is no addon status: give 0, 1 or 2",
      "grenade_launcher_status 'some' is no whole number",
    ]
  );
  assert_eq!(addons.slots[0].addons, []);
  assert_eq!(addons.slots[1].status, WeaponAddonStatus::Disabled);
}

#[test]
fn answers_none_for_an_item_declaring_no_addons() {
  assert_eq!(
    WeaponAddons::read_declared(&parse("[bread]\ncost = 5\n"), "bread"),
    None
  );
  assert!(WeaponAddons::read_declared(&parse(RIFLE), "wpn_rifle").is_some());
}
