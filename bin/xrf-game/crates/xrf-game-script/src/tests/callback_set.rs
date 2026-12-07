//! Callback sets: one bit per kind, set and cleared alone.

use crate::callback::callback_kind::CallbackKind;
use crate::callback::callback_set::CallbackSet;

#[test]
fn sets_and_clears_each_kind_alone() {
  let mut set: CallbackSet = CallbackSet::default();

  assert!(set.is_empty());

  set.insert(CallbackKind::NetSpawnAfter);
  set.insert(CallbackKind::TradeStart);
  set.insert(CallbackKind::Hit);

  assert!(set.contains(CallbackKind::Hit));
  assert!(!set.contains(CallbackKind::Death));
  assert_eq!(
    set.iter().collect::<Vec<CallbackKind>>(),
    vec![CallbackKind::TradeStart, CallbackKind::Hit, CallbackKind::NetSpawnAfter]
  );

  set.remove(CallbackKind::Hit);

  assert!(!set.contains(CallbackKind::Hit));
  assert!(set.contains(CallbackKind::TradeStart));
}
