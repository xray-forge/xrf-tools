use std::sync::Arc;

use crate::hook::hook::Hook;
use crate::hook::hook_kind::HookKind;
use crate::hook::hook_listing::HookListing;

type Guard = dyn Fn(u32) -> bool + Send + Sync;

fn can_enter() -> Hook<Guard> {
  Hook::new(
    "test.can_enter",
    HookKind::Guard,
    Arc::new(|value: u32| value < 10) as Arc<Guard>,
  )
}

#[test]
fn calls_its_default_until_a_script_replaces_it() {
  let mut hook: Hook<Guard> = can_enter();

  assert!(hook.get()(3));
  assert!(!hook.get()(30));

  hook.replace(Arc::new(|_: u32| false));

  assert!(!hook.get()(3));
  assert_eq!(hook.get_name(), "test.can_enter");
}

#[test]
fn wraps_the_function_it_replaces() {
  let mut hook: Hook<Guard> = can_enter();
  let wrapped: Arc<Guard> = hook.replace(Arc::new(|_: u32| true));

  hook.replace(Arc::new(move |value: u32| value != 5 && wrapped(value)));

  assert!(hook.get()(4));
  assert!(!hook.get()(5));
  assert!(!hook.get()(12));
}

#[test]
fn lists_its_name_kind_and_whether_it_holds_its_default_even_once_a_wrapper_replaced_it() {
  let mut hook: Hook<Guard> = can_enter();

  assert_eq!(
    hook.get_listing(),
    HookListing {
      name: String::from("test.can_enter"),
      kind: HookKind::Guard,
      is_default: true,
    }
  );

  let default: Arc<Guard> = hook.replace(Arc::new(|_: u32| true));

  hook.replace(default);

  assert!(!hook.get_listing().is_default);
  assert_eq!(hook.get_listing().kind.get_name(), "guard");
}
