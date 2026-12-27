//! Records written on one line: their reading, their patches, their refusals and their writing.

use xrf_math::glam::Vec3;

use crate::Definition;
use crate::issue::definition_issues::DefinitionIssues;
use crate::load::definition_loader::DefinitionLoader;
use crate::schema::definition_kind::DefinitionKind;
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
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[layer(&[(BASE, base)]), layer(&[(MOD, patch)])]);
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

#[test]
fn a_record_on_one_line_reads_as_its_dotted_fields() {
  let dotted: (Option<Camp>, Vec<String>) = load(DOTTED, "");
  let squads: &[CampSquad] = &dotted.0.as_ref().expect("the camp").squads;

  assert_eq!(dotted.1, [""; 0]);
  assert_eq!(squads[0].label, "one, two; three");
  assert_eq!(squads[0].orders[0].what, "chance(0.5, night)");
  assert_eq!(load(ONE_LINE, ""), dotted);
}

#[test]
fn a_patch_in_either_spelling_changes_only_the_fields_it_names() {
  let dotted: (Option<Camp>, Vec<String>) = load(DOTTED, "![camp.a]\nsquads.1.members = master\n");
  let squad: &CampSquad = &dotted.0.as_ref().expect("the camp").squads[0];

  assert_eq!(dotted.1, [""; 0]);
  assert_eq!(squad.members, ["master"]);
  assert_eq!(squad.place, Vec3::new(1.0, 2.5, -3.0), "the rest stays");
  assert_eq!(load(ONE_LINE, "![camp.a]\nsquads.1 = { members = [master] }\n"), dotted);

  let replaced: Camp = load(ONE_LINE, "![camp.a]\n!squads.1\nsquads.1 = { label = new }\n")
    .0
    .expect("the camp");

  assert!(replaced.squads[0].label == "new" && replaced.squads[0].members.is_empty());
}

#[test]
fn a_record_that_is_not_one_is_refused_by_its_line() {
  let tell = |line: &str| {
    let lines: Vec<String> = load(&format!("[camp.a]\n{line}\n"), "").1;

    assert_eq!(lines.len(), 1, "{line}: {lines:?}");

    lines[0].clone()
  };

  for (line, expected) in [
    ("squads.1 = {+info} 4, 2", "squads.1: is a condlist of X-Ray's configs"),
    ("label = {=is_night !info} a", "label: is a condlist of X-Ray's configs"),
    ("squads.1 = { label = a // b }", "squads.1: does not end with '}'"),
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
      "squads.1 = { label = a, orders.1 = { what = b } }",
      "squads.1: holds another brace",
    ),
    (
      "squads.1 = { members = [[a, b], [c]] }",
      "squads.1: holds 'members', which is not one list",
    ),
    (
      "squads.1 = { members = [a] b }",
      "squads.1: holds 'members', which is not one list",
    ),
    ("squads.1 = { members = [a, b }", "squads.1: lacks a ']'"),
    ("squads.1 = { label = a) }", "squads.1: has a ')' that closes nothing"),
    ("squads.1 = { Label = a }", "squads.1: 'Label' is no name"),
    (
      "squads.1 = { label = a, label = b }",
      "squads.1.label: is written already at base.ltx:2",
    ),
    (
      "squads = { label = a }",
      "squads: starts with a brace, which only a numbered record does",
    ),
    (
      "squads.1 = { label = [a, b] }",
      "squads.1.label: holds one value, which takes no square brackets",
    ),
    (
      "squads.1.members = [a, b]",
      "squads.1.members: stands in square brackets",
    ),
  ] {
    let told: String = tell(line);

    assert!(
      told.starts_with(&format!("base.ltx:2: failure: [camp.a] {expected}")),
      "{line}: {told}"
    );
  }

  assert_eq!(
    load(ONE_LINE, "![camp.a]\n>squads = { label = b }\n").1,
    [
      "mod.ltx:2: failure: [camp.a] squads: adds or removes a whole record, which '>' does not do: write the record under its number"
    ]
  );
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
