use crate::layer::game_extensions::GameExtensions;

/// A value of one type.
#[derive(Debug, Default, PartialEq)]
struct Count(u32);

/// A value of another type.
#[derive(Debug, Default, PartialEq)]
struct Name(&'static str);

#[test]
fn keeps_one_value_per_type_each_reached_by_its_type_alone() {
  let mut extensions: GameExtensions = GameExtensions::default();

  assert_eq!(extensions.get::<Count>(), None, "nothing before an insert");
  assert_eq!(extensions.get_mut::<Count>(), None);
  assert_eq!(extensions.insert(Count(1)), None, "the first of its type replaces none");
  assert_eq!(extensions.insert(Name("panels")), None, "another type sits beside it");
  assert_eq!(extensions.get::<Count>(), Some(&Count(1)));
  assert_eq!(extensions.get::<Name>(), Some(&Name("panels")));
  assert_eq!(
    extensions.get::<u32>(),
    None,
    "a type is no other type holding the same data"
  );
}

#[test]
fn replaces_a_types_value_on_insert_and_changes_it_in_place() {
  let mut extensions: GameExtensions = GameExtensions::default();

  extensions.insert(Count(1));
  extensions.insert(Name("panels"));

  assert_eq!(
    extensions.insert(Count(2)),
    Some(Count(1)),
    "the replaced value comes back"
  );
  assert_eq!(extensions.get::<Count>(), Some(&Count(2)));

  if let Some(count) = extensions.get_mut::<Count>() {
    count.0 += 1;
  }

  assert_eq!(extensions.get::<Count>(), Some(&Count(3)));
  assert_eq!(
    extensions.get::<Name>(),
    Some(&Name("panels")),
    "the other type is left as it was"
  );
}
