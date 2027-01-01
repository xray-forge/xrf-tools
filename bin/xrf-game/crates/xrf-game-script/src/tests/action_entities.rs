//! Entities that an action's parameters name, taken from their declaration.

use xrf_definition::DefinitionNames;
use xrf_game_definition::{
  Definition, DefinitionFields, DefinitionNamedValues, DefinitionPart, DefinitionReader, DefinitionSchema,
};
use xrf_game_expression::{ExpressionEntity, ExpressionRole, ExpressionScope};
use xrf_game_facts::FactDefinitions;

/// Parameters that hold entities in each written form.
#[derive(Clone, Debug, Definition, PartialEq)]
struct Order {
  /// Who gives it.
  giver: ExpressionEntity,
  /// Who takes it.
  taker: Option<ExpressionEntity>,
  /// Who sees it given.
  witnesses: Vec<ExpressionEntity>,
  /// Who else hears it.
  roles: DefinitionNamedValues<ExpressionEntity>,
  /// What is said.
  text: Option<String>,
}

/// Entities that an [`Order`] names.
struct Named(Vec<ExpressionEntity>);

impl DefinitionPart for Named {
  fn describe() -> &'static DefinitionSchema {
    Order::describe()
  }

  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self> {
    Order::read(reader)?;

    Some(Self(reader.list_entities::<Order>()))
  }
}

#[test]
fn lists_entities_of_each_form_that_declares_them() {
  let facts: FactDefinitions = FactDefinitions::default();
  let roles: [ExpressionRole; 2] = ["killer", "subject"].map(ExpressionRole::new);
  let scope: ExpressionScope<'_> = ExpressionScope {
    roles: &roles,
    ..ExpressionScope::of_facts(&facts)
  };
  let list = |fields: &[(&str, &str)]| -> Vec<ExpressionEntity> {
    let mut written: DefinitionFields = DefinitionFields::default();

    for (path, text) in fields {
      written.set(*path, *text);
    }

    let named: Named = written
      .read_in(&DefinitionNames::default(), scope)
      .unwrap_or_else(|issues| panic!("{issues:?}"));

    named.0
  };
  let [killer, subject] = roles.clone().map(ExpressionEntity::Role);

  assert_eq!(
    list(&[("giver", "actor"), ("text", "subject")]),
    [ExpressionEntity::Actor],
    "a text names nobody"
  );
  assert_eq!(
    list(&[
      ("giver", "subject"),
      ("taker", "killer"),
      ("witnesses", "killer, subject"),
      ("roles.listener", "actor")
    ]),
    [
      subject.clone(),
      killer.clone(),
      killer,
      subject,
      ExpressionEntity::Actor
    ]
  );
}
