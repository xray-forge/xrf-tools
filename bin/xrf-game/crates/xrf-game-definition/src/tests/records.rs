//! Lists in brackets and records on one line: their reading, their patches, their refusals and their writing.

use xrf_math::glam::Vec3;

use crate::Definition;
use crate::issue::definition_issues::DefinitionIssues;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::schema::definition_kind::DefinitionKind;
use crate::source::definition_layer::DefinitionLayer;
use crate::tests::fixtures::{BASE, MOD, layer};
use crate::write::definition_writer::DefinitionWriter;

struct CampKind;

impl DefinitionKind for CampKind {
  const NAME: &'static str = "camp";
}

/// A camp.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = CampKind)]
struct Camp {
  /// Its label.
  label: Option<String>,
  /// The squads in it, in order.
  squads: Vec<CampSquad>,
}

/// A squad of a camp.
#[derive(Clone, Debug, Definition, PartialEq)]
struct CampSquad {
  /// Its label.
  label: String,
  /// Its members.
  members: Vec<String>,
  /// Where it stands.
  #[field(default = "0, 0, 0")]
  place: Vec3,
  /// Its orders, in order.
  orders: Vec<CampOrder>,
}

/// An order of a squad.
#[derive(Clone, Debug, Definition, PartialEq)]
struct CampOrder {
  /// What to do.
  what: String,
  /// For how long.
  #[field(default = 1)]
  hours: u8,
}

/// Loads the camp `a` from a base layer and a mod's, with every issue as a line.
fn load(base: &str, patch: &str) -> (Option<Camp>, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<Camp>(),
    &[layer(&[(BASE, base)]), layer(&[(MOD, patch)])],
  );
  let camp: Option<Camp> = loader.read().remove("a");
  let issues: DefinitionIssues = loader.finish();

  (camp, issues.iter().map(ToString::to_string).collect())
}

const DOTTED: &str = "\
[camp.a.squads]
1.label = \"one, two; three\"
1.members = novice, veteran
1.place = 1, 2.5, -3
1.orders.1.what = chance(0.5, night)
1.orders.1.hours = 2
2.label = weapons\\ak
2.members =
";

const ONE_LINE: &str = "\
[camp.a.squads]
1 = { label = \"one, two; three\", members = [novice, veteran], place = [1, 2.5, -3] }
1.orders.1 = { what = chance(0.5, night), hours = 2 }
2 = {label=weapons\\ak,members=[]} ; a comment
";

const NESTED: &str = "\
[camp.a]
squads.1 = { label = \"one, two; three\", members = [novice, veteran], orders.1 = { what = chance(0.5, night), hours = 2 } }
squads.1.place = [1, 2.5, -3]
squads.2.label = weapons\\ak
squads.2.members = []
";

#[test]
fn a_record_on_one_line_reads_as_its_dotted_fields() {
  let dotted: (Option<Camp>, Vec<String>) = load(DOTTED, "");
  let squads: &[CampSquad] = &dotted.0.as_ref().expect("the camp").squads;

  assert_eq!(dotted.1, [""; 0]);
  assert_eq!(squads[0].label, "one, two; three");
  assert_eq!(squads[0].orders[0].what, "chance(0.5, night)");
  assert_eq!(load(ONE_LINE, ""), dotted);
  assert_eq!(load(NESTED, ""), dotted);
}

#[test]
fn a_dot_in_a_patch_changes_one_field_and_braces_write_the_whole_record() {
  let (camp, issues) = load(DOTTED, "![camp.a]\nsquads.1.members = master\n");
  let squad: CampSquad = camp.expect("the camp").squads.remove(0);

  assert_eq!(issues, [""; 0]);
  assert_eq!(squad.members, ["master"]);
  assert_eq!(squad.place, Vec3::new(1.0, 2.5, -3.0), "the rest stays");

  for patch in [
    "![camp.a]\nsquads.1 = { label = new }\nsquads.1.orders.1.what = wait\n",
    "![camp.a]\nsquads.1.orders.1.what = wait\nsquads.1 = { label = new }\n",
    "![camp.a]\n!squads.1.members\nsquads.1 = { label = new, orders.1 = { what = wait } }\n",
  ] {
    let (camp, issues) = load(ONE_LINE, patch);

    assert_eq!(issues, [""; 0], "{patch}");

    let squads: Vec<CampSquad> = camp.expect("the camp").squads;

    assert_eq!(squads.len(), 2, "{patch}");
    assert_eq!(
      squads[0],
      CampSquad {
        label: String::from("new"),
        members: Vec::new(),
        place: Vec3::ZERO,
        orders: vec![CampOrder {
          what: String::from("wait"),
          hours: 1,
        }],
      },
      "{patch}"
    );
  }

  assert_eq!(
    load(
      ONE_LINE,
      "![camp.a]\nsquads.1 = { label = b }\n[camp.b]\n![camp.a.squads]\n1 = { label = c }\n"
    )
    .1,
    ["mod.ltx:5: failure: [camp.a] squads.1: is changed already at mod.ltx:2"]
  );
}

/// Loads the camp `a` from a base layer and one for each of `mods`, `1.ltx` and on, with every issue as a line.
fn load_mods(base: &str, mods: &[&str]) -> (Vec<String>, Vec<String>) {
  let names: Vec<String> = (1..=mods.len()).map(|number| format!("{number}.ltx")).collect();
  let layers: Vec<DefinitionLayer> = [layer(&[(BASE, base)])]
    .into_iter()
    .chain(names.iter().zip(mods).map(|(name, text)| layer(&[(name, text)])))
    .collect();
  let mut loader: DefinitionLoader = DefinitionLoader::new(DefinitionKinds::default().with::<Camp>(), &layers);
  let camp: Camp = loader.read().remove("a").expect("the camp");

  (
    camp.squads.into_iter().map(|squad| squad.label).collect(),
    loader.finish().iter().map(ToString::to_string).collect(),
  )
}

#[test]
fn each_layer_adds_records_with_a_place_of_their_own() {
  let (labels, issues) = load_mods(
    "[camp.a]\nsquads.1.label = base\n",
    &[
      "![camp.a]\n>squads = { label = one, orders.1 = { what = wait } }\n>squads = { label = two }\n",
      "![camp.a.squads.1]\n>orders = { what = go }\n![camp.a]\n>squads = { label = three }\n",
    ],
  );

  assert_eq!(issues, [""; 0]);
  assert_eq!(labels, ["base", "one", "two", "three"]);
}

#[test]
fn two_layers_that_write_one_number_are_told_of() {
  let base: &str = "[camp.a]\nsquads.1.label = base\n";
  let added: &str = "![camp.a]\nsquads.2 = { label = one, orders.1 = { what = wait } }\n";
  let warning: &str = "warning: [camp.a] squads.2: is a record that another layer added at 1.ltx:2, and both write it: \
                       add one with '>squads = { ... }'";

  for (patch, labels) in [
    (
      "![camp.a]\nsquads.2.label = two\nsquads.2.orders.1.what = go\n",
      ["base", "two"],
    ),
    ("![camp.a]\nsquads.2 = { label = two }\n", ["base", "two"]),
  ] {
    assert_eq!(
      load_mods(base, &[added, patch]),
      (labels.map(String::from).to_vec(), vec![format!("2.ltx:2: {warning}")]),
      "{patch}"
    );
  }

  assert_eq!(
    load_mods(
      base,
      &[
        added,
        "![camp.a]\nsquads.1.label = changed\n!squads.2\n>squads = { label = two }\n"
      ]
    ),
    (vec![String::from("changed"), String::from("two")], Vec::new()),
    "a record of the base game is patched by its number, and one unset gives its number back"
  );
}

#[test]
fn a_list_keeps_its_items_whole_in_either_spelling_and_under_a_patch() {
  let read = |base: &str, patch: &str| {
    let (camp, issues) = load(&format!("[camp.a]\nsquads.1.label = a\n{base}\n"), patch);

    assert_eq!(issues, [""; 0], "{base} {patch}");

    camp.expect("the camp").squads.remove(0).members
  };

  for base in [
    "squads.1.members = \"one, two\", if(a, b)",
    "squads.1.members = [\"one, two\", if(a, b)]",
  ] {
    assert_eq!(read(base, ""), ["one, two", "if(a, b)"]);
    assert_eq!(
      read(
        base,
        "![camp.a]\n<squads.1.members = \"one, two\"\n>squads.1.members = [\"c, d\", e]\n"
      ),
      ["if(a, b)", "c, d", "e"]
    );
  }
}

#[test]
fn a_record_that_is_not_one_is_refused_by_its_line() {
  let tell = |line: &str| {
    let lines: Vec<String> = load(&format!("[camp.a]\n{line}\n"), "").1;

    assert_eq!(lines.len(), 1, "{line}: {lines:?}");

    lines[0].clone()
  };

  for (line, expected) in [
    ("squads.1 = {+info} 4, 2", "squads.1: is a condition list"),
    ("label = {=is_night !info} a", "label: is a condition list"),
    ("squads.1 = { label = a // b }", "squads.1: lacks a '}'"),
    ("squads.1 = { }", "squads.1: holds no field"),
    (
      "squads.1 = { label = a, }",
      "squads.1: has a comma with nothing beside it",
    ),
    (
      "squads.1 = { label = a, members = b, c }",
      "squads.1: holds 'c' with no '='",
    ),
    (
      "squads.1 = { label = a, members = [[a, b], [c]] }",
      "squads.1.members: holds '[a, b]' in its list, which takes plain values alone",
    ),
    (
      "squads.1 = { members = [a] b }",
      "squads.1: has 'b' where a comma belongs",
    ),
    (
      "squads = [{ label = a }]",
      "squads: is a list of records, each numbered",
    ),
    (
      "label = [old] camp",
      "label: has 'camp' after its closing bracket: a text that starts with a bracket or a brace takes quotes",
    ),
    (
      "squads.1 = { members = [a, b }",
      "squads.1: has a '}' that closes nothing",
    ),
    ("squads.1 = { label = a) }", "squads.1: has a ')' that closes nothing"),
    ("squads.1 = { Label = a }", "squads.1: 'Label' is no name"),
    (
      "squads.1 = { label = a, label = b }",
      "squads.1.label: is written already at base.ltx:2",
    ),
    (
      "squads = { label = a }",
      "squads.label: is a record of a list, which is named by its number",
    ),
    ("label = { a = b }", "label: holds one value, not fields of its own"),
    (
      "squads.1 = { label = [a, b] }",
      "squads.1.label: holds one value, not a list; a text that starts with a bracket takes quotes",
    ),
  ] {
    let told: String = tell(line);

    assert!(
      told.starts_with(&format!("base.ltx:2: failure: [camp.a] {expected}")),
      "{line}: {told}"
    );
  }

  for (line, expected) in [
    (
      "<squads = { label = b }",
      "squads: removes a whole record, which '<' does not do: unset it by its number, as '!squads.1'",
    ),
    (
      ">squads = { Label = b }",
      "squads: 'Label' is no name: write lowercase letters, digits, '_' and '-'",
    ),
    (">label = { a = b }", "label: holds one value, not fields of its own"),
    (
      ">squads.1.members = []",
      "squads.1.members: names nothing to add or remove",
    ),
    (
      ">squads.1.label = b",
      "squads.1.label: holds one value, not a list; a text that starts with a bracket takes quotes",
    ),
  ] {
    assert_eq!(
      load(ONE_LINE, &format!("![camp.a]\n{line}\n")).1,
      [format!("mod.ltx:2: failure: [camp.a] {expected}")]
    );
  }
}

#[test]
fn writes_a_record_on_one_line_where_it_fits_and_reads_back() {
  let mut writer: DefinitionWriter = DefinitionWriter::new::<Camp>();
  let wide: String = "bone, ".repeat(20) + "bone";

  writer.start_part("squads");
  writer.write("1.label", "a");
  writer.write("1.members", "novice, veteran");
  writer.write("1.place", "1, 2, 3");
  writer.write("2.label", "of one field");
  writer.write("3.label", "holds a list");
  writer.write("3.orders.1.what", "wait");
  writer.write("3.orders.1.hours", 2);
  writer.write("4.label", "one, two");
  writer.write("4.members", "novice");
  writer.write("5.label", "too wide");
  writer.write("5.members", &wide);

  let mut text: String = String::new();

  writer.finish().write("a", &mut text);

  assert_eq!(
    text,
    format!(
      "\
[camp.a.squads]
1 = {{ label = a, members = [novice, veteran], place = [1, 2, 3] }}
2.label = of one field
3.label = holds a list
3.orders.1 = {{ what = wait, hours = 2 }}
4.label = one, two
4.members = novice
5.label = too wide
5.members = {wide}
"
    )
  );
  assert_eq!(load(&text, "").1, [""; 0]);
}
