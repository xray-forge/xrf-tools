//! Schemas written as text.

use xrf_ltx::Ltx;

use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::tests::fixtures::read_clean;
use crate::write::ltx_schema_writer::LtxSchemaWriter;

/// File with every form of declaration, as the writer writes it.
const WRITTEN: &str = r#"[$ammo]
@kind = ammo
@description = "Rounds; a box or one."
cost = u32
"bone_\d+" = { type = f32, minimum = 0 }
"bone_\d+".description = "Damage of a bone."
* = any

[$rule]
@kind = rule
@built_in = [on_start, on_end]
@call = action
action = { enum = [add_fact, wait] }
action.description = "What it does, such as "wait"."
action.enum_descriptions.add_fact = "Adds a fact."
action.enum_descriptions.wait = "Waits; nothing else."
action.mapping.add_fact = $rule.add_fact
next = ?$rule[]

[$rule.add_fact]
fact = string

[$rule.place]
@value = { tuple = [string, ?f32] }

[$weapon]
ammo = { items = { reference = $ammo }, min_items = 1, max_items = 4 }
color = { type = vector, minimum = 0, maximum = 1, default = [0, 0.5, 1] }
fire = $rule.add_fact
magnification = { type = f32, default = 4 }
modes = { items = { any_of = [{ type = i8, minimum = 2 }, { enum = [single, automatic] }] }, optional = true }
places = ?$rule.place
protection = { keys = { reference = $ammo }, values = f32, optional = true }
rate = { type = f32, exclusive_minimum = 0, exclusive_maximum = 6000.5, unit = "rounds, a minute" }
states = { values = $rule }
"#;

#[test]
fn a_written_file_reads_back_as_its_schemas_and_is_formatted() {
  let schemas: LtxSchemaSet = read_clean(WRITTEN);
  let written: String = LtxSchemaWriter::write(&schemas);

  assert_eq!(written, WRITTEN);
  assert_eq!(read_clean(&written), schemas);
  assert_eq!(
    Ltx::format_from_str(&written).expect("it parses").replace("\r\n", "\n"),
    written
  );
}

#[test]
fn a_field_takes_its_shortest_form() {
  assert_eq!(
    LtxSchemaWriter::write(&read_clean(
      "[$a]\nx = { type = f32, optional = true }\ny = { items = string }\nz = { type = $a, optional = true }"
    )),
    "[$a]\nx = ?f32\ny = string[]\nz = ?$a\n"
  );
}
