//! Field digests name the fields two states part in, by their path of names, an item of a list in its field's.

use crate::Archived as ArchivedDerive;
use crate::archive::field_digests::FieldDigests;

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

fn digest(cart: &Cart) -> FieldDigests {
  let mut digests: FieldDigests = FieldDigests::default();

  cart.write(&mut digests);
  digests
}

#[test]
fn names_each_field_two_states_part_in_and_none_where_they_match() {
  let cart: Cart = Cart {
    load: 3,
    wheels: vec![Wheel::default(); 4],
    driver: Some(String::from("Sid")),
  };
  let mut other: Cart = cart.clone();

  assert!(digest(&cart).find_differences(&digest(&other)).is_empty());

  other.wheels[2].spin = 0.5;
  other.driver = None;

  let (left, right): (FieldDigests, FieldDigests) = (digest(&cart), digest(&other));

  // The third wheel's spin in its field, the driver's absence where the variant is told and its name only in one.
  assert_eq!(
    left.find_differences(&right),
    vec!["driver", "driver.Some", "wheels.spin"]
  );
}
