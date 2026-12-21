use std::sync::Arc;

use crate::content::{ContentHold, ContentId, ContentStore};

#[test]
fn holds_the_same_bytes_once_for_every_holder() {
  let store: ContentStore = ContentStore::new(1024);
  let first: ContentHold = store.hold();
  let second: ContentHold = store.hold();

  let id: ContentId = first.put(Arc::from(vec![1; 100])).expect("holds");

  assert_eq!(second.put(Arc::from(vec![1; 100])).expect("shares"), id);
  assert_eq!(store.get_held_bytes(), 100);

  drop(first);

  assert_eq!(second.get(id).as_deref(), Some(&[1_u8; 100][..]));

  drop(second);

  assert_eq!(store.get_held_bytes(), 0);
}

#[test]
fn lets_go_what_a_holder_no_longer_reaches() {
  let store: ContentStore = ContentStore::new(1024);
  let hold: ContentHold = store.hold();
  let kept: ContentId = hold.put(Arc::from(vec![1; 10])).expect("holds");
  let dropped: ContentId = hold.put(Arc::from(vec![2; 10])).expect("holds");

  hold.retain([kept]);

  assert!(hold.contains(kept));
  assert!(!hold.contains(dropped));
  assert_eq!(store.get_held_bytes(), 10);
}

#[test]
fn names_content_by_its_hexadecimal_digits_and_refuses_any_other_text() {
  let id: ContentId = ContentId::of(b"texels");
  let text: String = id.to_string();

  assert_eq!(text.len(), 32);
  assert_eq!(text.parse::<ContentId>(), Ok(id));
  assert_eq!(serde_json::to_string(&id).unwrap(), format!("\"{text}\""));
  assert_eq!(serde_json::from_str::<ContentId>(&format!("\"{text}\"")).unwrap(), id);

  for wrong in [
    "",
    &text[1..],
    &format!("+{}", &text[1..]),
    &text.to_uppercase().replace('A', "g"),
  ] {
    assert!(wrong.parse::<ContentId>().is_err(), "expect '{wrong}' refused");
  }
}

#[test]
fn lets_the_least_recently_reached_go_over_the_budget() {
  let store: ContentStore = ContentStore::new(250);
  let hold: ContentHold = store.hold();
  let oldest: ContentId = hold.put(Arc::from(vec![1; 100])).expect("holds");
  let read: ContentId = hold.put(Arc::from(vec![2; 100])).expect("holds");

  hold.get(oldest);

  let newest: ContentId = hold.put(Arc::from(vec![3; 100])).expect("holds");

  assert!(hold.contains(oldest) && hold.contains(newest));
  assert!(!hold.contains(read));
  assert_eq!(store.get_held_bytes(), 200);

  let whole: ContentId = hold.put(Arc::from(vec![4; 300])).expect("is let go at once");

  assert!(!hold.contains(whole));
}
