//! Bits of callback sets.

use crate::callback::callback_set::CallbackSet;
use crate::event::script_event_kind::ScriptEventKind;

#[test]
fn sets_and_clears_each_kind_alone() {
  for kind in ScriptEventKind::LIST {
    let mut set: CallbackSet = CallbackSet::default();

    set.insert(kind);
    assert_eq!(
      ScriptEventKind::LIST.map(|other| set.contains(other)),
      ScriptEventKind::LIST.map(|other| other == kind)
    );

    set.remove(kind);
    assert!(set.is_empty());
  }
}
