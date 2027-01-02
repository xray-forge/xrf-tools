use crate::definition::fact_definitions::FactDefinitions;
use crate::tests::fixtures::{FACTS, declare, load};

#[test]
fn reads_each_type_with_its_default_or_an_empty_value() {
  let definitions: FactDefinitions = declare(FACTS);
  let facts: Vec<String> = definitions
    .iter()
    .map(|(id, fact)| {
      assert_eq!(definitions.find(&fact.name), Some(id));

      format!("{} {:?} {}", fact.name, fact.r#type, fact.default)
    })
    .collect();

  assert_eq!(
    facts,
    [
      "brought Integer -2",
      "guide Object none",
      "open Boolean true",
      "robbed Boolean false",
      "wanted Definition(\"item\") bread",
    ]
  );
}

#[test]
fn refuses_a_name_that_a_condition_reads_as_something_else() {
  let (definitions, issues) = load("[fact.true]\n[fact.12]\n[fact.robbed]\n");

  assert_eq!(definitions.len(), 1);
  assert_eq!(issues.len(), 2, "{issues:?}");

  for (issue, name) in issues.iter().zip(["true", "12"]) {
    assert!(
      issue.ends_with(&format!(
        "[fact.{name}]: a condition reads '{name}' as a word of its own or a number: name the fact otherwise"
      )),
      "{issue}"
    );
  }
}

#[test]
fn refuses_a_type_of_an_unknown_kind_and_a_default_the_type_does_not_take() {
  for (fields, issue) in [
    ("default = yes", "default: 'yes' is neither 'true' nor 'false'"),
    (
      "type = integer\ndefault = 1.5",
      "default: '1.5' is no whole number from -2147483648 to 2147483647",
    ),
    (
      "type = object\ndefault = 5",
      "default: '5' is not 'none', the only text a fact that holds an object takes, as an id belongs to one game",
    ),
    (
      "type = definition",
      "type: 'definition' is no type of a fact: write 'boolean', 'integer', 'object' or 'definition(<kind>)', as in \
       'definition(entity)'",
    ),
    ("type = definition(itme)", "type: 'itme' is no kind of definition"),
    (
      "type = definition(item)\ndefault = bred",
      "default: nothing declares [item.bred]; did you mean 'bread'?",
    ),
  ] {
    let (_, issues) = load(&format!("[item.bread]\n[fact.test]\n{fields}\n"));

    assert_eq!(issues.len(), 1, "{fields}: {issues:?}");
    assert!(issues[0].ends_with(issue), "{fields}: {issues:?}");
  }
}
