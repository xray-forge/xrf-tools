//! Field digests name the fields two states part in, by their path of names, an item of a list in its field's; to a
//! depth, by struct fields alone, the same fields for every state, beside the whole digest of the values.

use crate::Archived as ArchivedDerive;
use crate::archived::archived::Archived;
use crate::digest::field_digests::FieldDigests;
use crate::digest::state_hasher::StateHasher;

#[derive(Clone, Debug, Default, PartialEq, ArchivedDerive)]
struct Wheel {
  spin: f32,
  is_flat: bool,
}

#[derive(Clone, Debug, Default, PartialEq, ArchivedDerive)]
struct Cart {
  load: u32,
  wheels: Vec<Wheel>,
  driver: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, ArchivedDerive)]
struct Train {
  name: String,
  cart: Cart,
  spare: Option<Wheel>,
}

/// Returns the field digests of `value`, to `depth` names when given.
fn digest<T: Archived>(value: &T, depth: Option<usize>) -> FieldDigests {
  let mut digests: FieldDigests = depth.map_or_else(FieldDigests::default, FieldDigests::at_depth);

  value.write(&mut digests);
  digests
}

/// Returns a train of four wheels with a driver.
fn train() -> Train {
  Train {
    name: String::from("Express"),
    cart: Cart {
      load: 3,
      wheels: vec![Wheel::default(); 4],
      driver: Some(String::from("Sid")),
    },
    spare: Some(Wheel {
      spin: 0.0,
      is_flat: true,
    }),
  }
}

#[test]
fn names_each_field_two_states_part_in_and_none_where_they_match() {
  let cart: Cart = Cart {
    load: 3,
    wheels: vec![Wheel::default(); 4],
    driver: Some(String::from("Sid")),
  };
  let mut other: Cart = cart.clone();

  assert!(digest(&cart, None).find_differences(&digest(&other, None)).is_empty());

  other.wheels[2].spin = 0.5;
  other.driver = None;

  let (left, right): (FieldDigests, FieldDigests) = (digest(&cart, None), digest(&other, None));

  // The third wheel's spin in its field, the driver's absence where the variant is told and its name only in one.
  assert_eq!(
    left.find_differences(&right),
    vec!["driver", "driver.Some", "wheels.spin"]
  );
}

#[test]
fn takes_every_value_into_the_whole_digest_as_the_hasher_does() {
  for depth in [None, Some(1), Some(2), Some(5)] {
    assert_eq!(
      digest(&train(), depth).get_whole(),
      StateHasher::hash_of(&train()),
      "{depth:?}"
    );
  }
}

#[test]
fn names_fields_to_a_depth_by_struct_fields_alone_the_same_for_every_state() {
  let mut bare: Train = train();

  bare.cart.wheels.clear();
  bare.cart.driver = None;
  bare.spare = None;

  // A list's items and a variant's payload fold into the field holding them, whatever the state holds.
  for state in [train(), bare] {
    assert_eq!(
      digest(&state, Some(2)).list_paths().collect::<Vec<&str>>(),
      ["name", "cart.load", "cart.wheels", "cart.driver", "spare"]
    );
    assert_eq!(
      digest(&state, Some(1)).list_paths().collect::<Vec<&str>>(),
      ["name", "cart", "spare"]
    );
  }
}

#[test]
fn tells_the_fields_to_a_depth_two_states_part_in() {
  let mut other: Train = train();

  other.cart.wheels[1].is_flat = true;
  other.spare = None;

  let (left, right): (FieldDigests, FieldDigests) = (digest(&train(), Some(2)), digest(&other, Some(2)));

  assert_eq!(left.find_differences(&right), vec!["cart.wheels", "spare"]);
  assert_eq!(left.get_hash("name"), right.get_hash("name"));
  assert_eq!(left.get_hash("cart.load"), Some(StateHasher::hash_of(&3u32)));
  assert_eq!(left.get_hash("cart"), None);
}
