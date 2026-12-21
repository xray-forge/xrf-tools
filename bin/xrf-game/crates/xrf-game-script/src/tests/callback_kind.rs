//! Callback kinds: `ECallbackType`'s order with every optional kind, each found by its script name.

use xrf_collections::BTreeSet;

use crate::callback::callback_kind::CallbackKind;

#[test]
fn lists_every_kind_in_the_engines_order() {
  for (index, kind) in CallbackKind::ALL.into_iter().enumerate() {
    assert_eq!(usize::from(kind.get_index()), index, "{kind:?}");
  }

  assert_eq!(CallbackKind::Death.get_index(), 8);
  assert_eq!(CallbackKind::Hit.get_index(), 16);
  assert_eq!(CallbackKind::WeaponFired.get_index(), 48);
  assert_eq!(CallbackKind::NetSpawnAfter.get_index(), 57);
}

#[test]
fn finds_each_kind_by_its_one_script_name() {
  let names: BTreeSet<&str> = CallbackKind::ALL.into_iter().map(CallbackKind::get_name).collect();

  assert_eq!(names.len(), CallbackKind::ALL.len());

  for kind in CallbackKind::ALL {
    assert_eq!(CallbackKind::from_name(kind.get_name()), Some(kind));
  }

  assert_eq!(CallbackKind::from_name("weapon_fired"), Some(CallbackKind::WeaponFired));
  assert_eq!(CallbackKind::from_name("on_weapon_fired"), None);
}
