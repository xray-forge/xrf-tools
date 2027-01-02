//! Objects that an action's parameters name, taken from their declaration.

use xrf_definition::DefinitionNames;
use xrf_game_definition::{
  Definition, DefinitionFields, DefinitionNamedValues, DefinitionPart, DefinitionReader, DefinitionSchema,
};
use xrf_game_expression::{ExpressionField, ExpressionObject, ExpressionScope, ExpressionType};
use xrf_game_facts::FactDefinitions;

/// Parameters that hold objects in each written form.
#[derive(Clone, Debug, Definition, PartialEq)]
struct Order {
  /// Who gives it.
  giver: ExpressionObject,
  /// Who takes it.
  taker: Option<ExpressionObject>,
  /// Who sees it given.
  witnesses: Vec<ExpressionObject>,
  /// Who else hears it.
  others: DefinitionNamedValues<ExpressionObject>,
  /// What is said.
  text: Option<String>,
}

/// Objects that an [`Order`] names.
struct Named(Vec<ExpressionObject>);

impl DefinitionPart for Named {
  fn describe() -> &'static DefinitionSchema {
    Order::describe()
  }

  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self> {
    Order::read(reader)?;

    Some(Self(reader.list_objects::<Order>()))
  }
}

#[test]
fn lists_objects_of_each_form_that_declares_them() {
  let facts: FactDefinitions = FactDefinitions::default();
  let fields: [ExpressionField; 2] =
    ["killer", "subject"].map(|name| ExpressionField::new(name, ExpressionType::Object));
  let scope: ExpressionScope<'_> = ExpressionScope {
    fields: &fields,
    ..ExpressionScope::of_facts(&facts)
  };
  let list = |fields: &[(&str, &str)]| -> Vec<ExpressionObject> {
    let mut written: DefinitionFields = DefinitionFields::default();

    for (path, text) in fields {
      written.set(*path, *text);
    }

    let named: Named = written
      .read_in(&DefinitionNames::default(), scope)
      .unwrap_or_else(|issues| panic!("{issues:?}"));

    named.0
  };
  let [killer, subject] = fields.clone().map(|field| ExpressionObject::Event(field.name));

  assert_eq!(
    list(&[("giver", "actor"), ("text", "event.subject")]),
    [ExpressionObject::Actor],
    "a text names nobody"
  );
  assert_eq!(
    list(&[
      ("giver", "event.subject"),
      ("taker", "event.killer"),
      ("witnesses", "event.killer, event.subject"),
      ("others.listener", "actor")
    ]),
    [
      subject.clone(),
      killer.clone(),
      killer,
      subject,
      ExpressionObject::Actor
    ]
  );
}
