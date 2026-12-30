use crate::clip::clip_group::ClipGroup;

fn split(names: &[String]) -> Vec<(Option<String>, usize)> {
  let names: Vec<&str> = names.iter().map(String::as_str).collect();
  let groups: Vec<ClipGroup> = ClipGroup::split(&names);
  let mut motions: Vec<usize> = groups.iter().flat_map(|it| it.motions.iter().copied()).collect();

  motions.sort_unstable();

  assert_eq!(
    motions,
    (0..names.len()).collect::<Vec<usize>>(),
    "expect every motion once"
  );

  groups.into_iter().map(|it| (it.name, it.motions.len())).collect()
}

fn list_names(words: &str, count: usize) -> impl Iterator<Item = String> {
  (0..count).map(move |it| format!("{words}_{it}"))
}

#[test]
fn keeps_a_bank_whole_until_it_is_large() {
  assert_eq!(split(&list_names("idle", 100).collect::<Vec<String>>()), [(None, 100)]);
}

#[test]
fn splits_a_large_bank_by_the_words_its_names_begin_with() {
  let names: Vec<String> = list_names("idle", 40)
    .chain(list_names("walk_fwd", 60))
    .chain(list_names("walk_back", 60))
    .chain(list_names("Walk_turn", 9))
    .chain(["walk", "hello", "a\\b", "$editor"].map(String::from))
    .collect();
  let name = |name: &str| Some(String::from(name));

  assert_eq!(
    split(&names),
    [
      (name("idle"), 40),
      (name("walk_back"), 60),
      (name("walk_fwd"), 60),
      (name("walk_other"), 10),
      (name("other"), 3),
    ]
  );
}

#[test]
fn keeps_the_word_of_the_rest_for_the_rest() {
  let names: Vec<String> = list_names("other", 60)
    .chain(list_names("idle", 60))
    .chain(["hello".into()])
    .collect();

  assert_eq!(split(&names), [(Some("idle".into()), 60), (Some("other".into()), 61)]);
}

#[test]
fn stops_at_names_that_make_no_file() {
  let long: String = "a_".repeat(4000);
  let names: Vec<String> = list_names(&long, 60)
    .chain(list_names(&"b".repeat(300), 60))
    .chain(list_names("con", 20))
    .collect();
  let groups: Vec<(Option<String>, usize)> = split(&names);

  assert_eq!(groups, [(Some("a".into()), 60), (Some("other".into()), 80)]);

  let groups: Vec<(Option<String>, usize)> = split(&list_names(&long, 101).collect::<Vec<String>>());

  assert_eq!(groups.len(), 1);
  assert!(groups[0].0.as_ref().is_some_and(|it| it.len() < 80));
}
