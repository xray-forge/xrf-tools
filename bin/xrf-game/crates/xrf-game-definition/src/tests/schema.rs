//! Schemas the derive declares for a kind.

use std::ops::Bound;

use crate::read::definition_part::DefinitionPart;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;
use crate::schema::definition_value_type::DefinitionValueType;
use crate::tests::fixtures::{Effect, Weapon, WeaponFire};

#[test]
fn a_kind_describes_its_fields_from_the_struct_it_reads_into() {
  let [fire, sway, hud_scale, on_hit] = Weapon::describe().fields.as_slice() else {
    panic!("four fields");
  };

  assert_eq!((fire.name, fire.help), ("fire", "How it fires."));
  assert!(matches!(fire.shape, DefinitionShape::Part(part) if part().help == "How a firearm fires."));
  assert_eq!(sway.presence, DefinitionPresence::Optional);
  assert_eq!(hud_scale.presence, DefinitionPresence::Default("1.0"));
  assert_eq!(
    (hud_scale.bounds.min, hud_scale.bounds.max),
    (Bound::Excluded(0.0), Bound::Included(2.0))
  );
  assert!(matches!(
    on_hit.shape,
    DefinitionShape::Value(DefinitionValueType::Reference("effect"))
  ));

  let rate: &DefinitionFieldSchema = &WeaponFire::describe().fields[0];

  assert_eq!(
    (rate.presence, rate.unit),
    (DefinitionPresence::Required, Some("rounds a minute"))
  );
}

#[test]
fn a_list_is_one_line_of_values_or_numbered_records_by_what_it_holds() {
  assert!(matches!(
    WeaponFire::describe().fields[1].shape,
    DefinitionShape::List(DefinitionValueType::Choice([single, automatic]))
      if single.name == "single" && automatic.help == "As many as it is held for."
  ));
  assert!(matches!(
    Effect::describe().fields[1].shape,
    DefinitionShape::Records(change) if change().fields.len() == 2
  ));
}
