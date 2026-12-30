//! The issues a file that does not parse leaves out.

use crate::tests::fixtures::{BASE, layer, load_layers};

#[test]
fn what_a_broken_file_may_hold_is_not_told_as_missing() {
  let loaded = load_layers(&[layer(&[
    (
      BASE,
      "[weapon.a]\nfire.rate = fast\non_hit = burning\n![weapon.b]\nfire.rate = 1\n",
    ),
    ("broken.ltx", "[effect.burning\n"),
  ])]);

  assert_eq!(
    loaded.lines(),
    [
      "base.ltx:2: failure: [weapon.a] fire.rate: 'fast' is no number",
      "broken.ltx:1: failure: Failed to parse section statement without closing bracket ']'",
    ]
  );
}
