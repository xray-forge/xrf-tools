//! Standard LTX resolution, checked on whole trees.

use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_testing::{GeneratedResources, GeneratedTree};

use crate::binding::LtxSectionWrite;
use crate::ltx::{Ltx, Section};
use crate::syntax::ROOT_SECTION;

fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
  GeneratedTree::fill(&format!("ltx_contract/{name}"), files).expect("config tree")
}

fn dump(ltx: &Ltx) -> String {
  let mut dumped: String = String::new();

  for name in ltx.sections() {
    let section: &Section = ltx.section(name).expect("listed section to resolve");

    dumped.push('[');
    dumped.push_str(name);
    dumped.push(']');

    if !section.inherited.is_empty() {
      dumped.push(':');
      dumped.push_str(&section.inherited.join(","));
    }

    dumped.push('\n');

    for (key, value) in section {
      dumped.push_str("  ");
      dumped.push_str(key);
      dumped.push_str(" = ");
      dumped.push_str(value);
      dumped.push('\n');
    }
  }

  dumped
}

fn dump_full(root: &Path, entry: &str) -> XrfResult<String> {
  Ok(dump(&Ltx::read_from_file_standard(root.join(entry))?))
}

fn assert_dump(actual: &str, expected: &str) {
  assert_eq!(
    actual.lines().collect::<Vec<&str>>(),
    expected.lines().collect::<Vec<&str>>()
  );
}

fn assert_formatted(actual: &str, expected: &str) {
  assert_eq!(
    actual.split("\r\n").collect::<Vec<&str>>(),
    expected.split('\n').collect::<Vec<&str>>()
  );
}

const VANILLA_SYSTEM: &str = "; Vanilla-shaped entry point\r
\r
#include \"sections\\base.ltx\"\r
#include \"sections\\items.ltx\"\r
\r
root_field = root value\r
\r
[main]\r
name = main section ; trailing note\r
count = 4\r
";

const VANILLA_BASE: &str = "[base]\r
hp = 100\r
armor = 10\r
";

const VANILLA_ITEMS: &str = "shared_root = from items\r
\r
[item_base]:base\r
armor = 20\r
cost = 500\r
\r
[item_special]:item_base\r
cost = 900\r
rare = true\r
";

#[test]
fn resolves_a_vanilla_shaped_tree() -> XrfResult {
  let root: PathBuf = tree(
    "vanilla",
    &[
      ("system.ltx", VANILLA_SYSTEM),
      ("sections\\base.ltx", VANILLA_BASE),
      ("sections\\items.ltx", VANILLA_ITEMS),
    ],
  );

  // Included sections come first in include order, then the entry point's own; root fields of every file merge.
  assert_dump(
    &dump_full(&root, "system.ltx")?,
    "[base]
  hp = 100
  armor = 10
[]
  shared_root = from items
  root_field = root value
[item_base]
  hp = 100
  armor = 20
  cost = 500
[item_special]
  hp = 100
  armor = 20
  cost = 900
  rare = true
[main]
  name = main section
  count = 4
",
  );

  Ok(())
}

#[test]
fn formats_a_vanilla_shaped_entry_point() -> XrfResult {
  // Only whitespace is normalized, and a blank line precedes every section header but the first.
  assert_formatted(
    &Ltx::format_from_str(VANILLA_SYSTEM)?,
    "; Vanilla-shaped entry point
#include \"sections\\base.ltx\"
#include \"sections\\items.ltx\"
root_field = root value

[main]
name = main section ; trailing note
count = 4
",
  );

  Ok(())
}

#[test]
fn resolves_a_coc_shaped_wildcard_tree() -> XrfResult {
  let root: PathBuf = tree(
    "coc_wildcard",
    &[
      ("system.ltx", "#include \"items\\w_*.ltx\"\n\n[system]\nversion = 1\n"),
      ("items\\w_ak74.ltx", "[wpn_ak74]\ncost = 4000\n"),
      ("items\\w_pm.ltx", "[wpn_pm]\ncost = 900\n"),
      ("items\\ignored.ltx", "[not_included]\nvalue = 1\n"),
    ],
  );

  // Wildcard matches are sorted, so the merged order does not depend on directory order.
  assert_dump(
    &dump_full(&root, "system.ltx")?,
    "[wpn_ak74]
  cost = 4000
[wpn_pm]
  cost = 900
[system]
  version = 1
",
  );

  Ok(())
}

#[test]
fn resolves_a_tree_of_late_includes_and_deep_inheritance() -> XrfResult {
  let root: PathBuf = tree(
    "extended",
    &[
      (
        "system.ltx",
        "[loadout_defaults]\nammo = 30\n\n#include \"npc\\loadouts.ltx\"\n",
      ),
      (
        "npc\\loadouts.ltx",
        "#include \"ranks\\novice.ltx\"\n\n[loadout_base]:loadout_defaults\nweapon = wpn_pm\n",
      ),
      (
        "npc\\ranks\\novice.ltx",
        "[novice]:loadout_base\nweapon = wpn_ak74\nrank = 1\n",
      ),
    ],
  );

  // A nested include resolves against its own directory, and `novice` finds its parent in the grandparent file, since
  // inheritance runs after every include is merged.
  //
  // Inheritance places a parent before its child, so the result is not in merged order:
  // `novice, loadout_base, loadout_defaults`.
  assert_dump(
    &dump_full(&root, "system.ltx")?,
    "[loadout_defaults]
  ammo = 30
[loadout_base]
  ammo = 30
  weapon = wpn_pm
[novice]
  ammo = 30
  weapon = wpn_ak74
  rank = 1
",
  );

  Ok(())
}

#[test]
fn resolution_reorders_sections_so_a_parent_precedes_its_child() -> XrfResult {
  let parsed: Ltx = Ltx::read_from_str("[child]:parent\nb = 2\n\n[parent]\na = 1\n")?;

  assert_eq!(parsed.sections().collect::<Vec<&str>>(), vec!["child", "parent"]);

  assert_eq!(
    parsed.into_inherited()?.sections().collect::<Vec<&str>>(),
    vec!["parent", "child"]
  );

  Ok(())
}

#[test]
fn merges_root_fields_from_every_included_file_in_include_order() -> XrfResult {
  let root: PathBuf = tree(
    "root_fields",
    &[
      (
        "system.ltx",
        "#include \"first.ltx\"\n#include \"second.ltx\"\nowner = entry\n",
      ),
      ("first.ltx", "shared = first\nfirst_only = 1\n"),
      ("second.ltx", "shared = second\nsecond_only = 2\n"),
    ],
  );

  // A later file overwrites a root key, which keeps its first position.
  assert_dump(
    &dump_full(&root, "system.ltx")?,
    "[]
  shared = second
  first_only = 1
  second_only = 2
  owner = entry
",
  );

  Ok(())
}

#[test]
fn rejects_a_section_declared_in_two_included_files() -> XrfResult {
  let root: PathBuf = tree(
    "duplicate_across_includes",
    &[
      ("system.ltx", "#include \"first.ltx\"\n#include \"second.ltx\"\n"),
      ("first.ltx", "[shared]\nvalue = 1\n"),
      ("second.ltx", "[shared]\nvalue = 2\n"),
    ],
  );

  let error: String = Ltx::read_from_file_standard(root.join("system.ltx"))
    .expect_err("a section declared twice across includes to be refused")
    .to_string();

  assert!(error.contains("duplicate section 'shared'"), "{error}");

  Ok(())
}

#[test]
fn rejects_a_section_declared_twice_in_one_file() {
  let error: String = Ltx::read_from_str("[shared]\na = 1\n\n[shared]\nb = 2\n")
    .expect_err("a section declared twice in one file to be refused")
    .to_string();

  assert!(error.contains("'shared' is declared twice"), "{error}");
}

#[test]
fn rejects_the_same_include_named_twice() {
  let error: String = Ltx::read_from_str("#include \"a.ltx\"\n#include \"a.ltx\"\n")
    .expect_err("the same include named twice to be refused")
    .to_string();

  assert!(error.contains("more than once"), "{error}");
}

#[test]
fn rejects_an_include_that_does_not_name_an_ltx_file() {
  let error: String = Ltx::read_from_str("#include \"config.xml\"\n")
    .expect_err("a non-ltx include to be refused")
    .to_string();

  assert!(error.contains(".ltx extension"), "{error}");
}

#[test]
fn accepts_both_spellings_of_an_include_statement() -> XrfResult {
  let root: PathBuf = tree(
    "include_spellings",
    &[
      (
        "system.ltx",
        "#include \"quoted.ltx\"\n#include(\"parenthesized.ltx\")\n",
      ),
      ("quoted.ltx", "[quoted]\n"),
      ("parenthesized.ltx", "[parenthesized]\n"),
    ],
  );

  let ltx: Ltx = Ltx::read_from_file_standard(root.join("system.ltx"))?;

  assert!(ltx.has_section("quoted"));
  assert!(ltx.has_section("parenthesized"));

  Ok(())
}

#[test]
fn treats_a_missing_include_with_a_ts_sibling_as_nothing_to_merge() -> XrfResult {
  let root: PathBuf = tree(
    "ts_sibling",
    &[
      ("system.ltx", "#include \"generated.ltx\"\n[present]\nvalue = 1\n"),
      ("generated.ts", "// the generator's input, not a config\n"),
    ],
  );

  // A config not generated yet merges nothing; without its `.ts` sibling the same include is an error.
  let ltx: Ltx = Ltx::read_from_file_standard(root.join("system.ltx"))?;

  assert!(ltx.has_section("present"));
  assert!(!ltx.has_section("generated"));

  Ok(())
}

#[test]
fn reports_a_missing_include_with_no_ts_sibling() -> XrfResult {
  let root: PathBuf = tree("missing_include", &[("system.ltx", "#include \"absent.ltx\"\n")]);

  assert!(Ltx::read_from_file_standard(root.join("system.ltx")).is_err());

  Ok(())
}

#[test]
fn refuses_to_inherit_a_section_that_is_declared_nowhere() {
  let error: String = Ltx::read_from_str("[child]:missing\n")
    .expect("parsing records the parent")
    .into_inherited()
    .expect_err("inheriting an undeclared section to be refused")
    .to_string();

  assert!(error.contains("Failed to inherit unknown section [missing]"), "{error}");
}

#[test]
fn refuses_a_section_that_inherits_itself() {
  let error: String = Ltx::read_from_str("[loop]:loop\n")
    .expect("parsing records the parent")
    .into_inherited()
    .expect_err("a self-inheriting section to be refused")
    .to_string();

  assert!(error.contains("cannot inherit self"), "{error}");
}

#[test]
fn refuses_sections_that_inherit_each_other() {
  for (text, chain) in [
    ("[a]:b\n[b]:a\n", "a -> b -> a"),
    ("[a]:b\n[b]:c\n[c]:a\n", "a -> b -> c -> a"),
    ("[leaf]:a\n[a]:b\n[b]:a\n", "a -> b -> a"),
  ] {
    let error: String = Ltx::read_from_str(text)
      .expect("parsing records the parents")
      .into_inherited()
      .expect_err("a cycle to be refused")
      .to_string();

    assert!(
      error.contains(&format!("Inheritance cycle: {chain};")),
      "{text:?}: {error}"
    );
  }
}

#[test]
fn sections_inherit_down_to_the_deepest_line_that_is_resolved() -> XrfResult {
  let nest = |sections: usize| -> String {
    (1..sections)
      .rev()
      .map(|index| format!("[s{index}]:s{}\n", index - 1))
      .collect()
  };
  let resolve = |text: &str| -> XrfResult<Ltx> { Ltx::read_from_str(text)?.into_inherited() };
  let base: &str = "[s0]\na = 1\n";
  let deepest: Ltx = resolve(&format!("{}{base}", nest(Ltx::MAX_INHERITANCE_DEPTH)))?;

  assert_eq!(deepest.section("s255").and_then(|section| section.get("a")), Some("1"));

  // A parent resolved already takes no place in the line.
  let deepest: Ltx = resolve(&format!("{base}{}", nest(Ltx::MAX_INHERITANCE_DEPTH + 1)))?;

  assert_eq!(deepest.section("s256").and_then(|section| section.get("a")), Some("1"));

  let error: String = resolve(&format!("{}{base}", nest(20_000)))
    .expect_err("a deeper line to be refused")
    .to_string();

  assert!(error.contains("more than 256 sections inherit one another"), "{error}");

  Ok(())
}

#[test]
fn refuses_includes_that_form_a_loop() {
  let root: PathBuf = tree(
    "include_loop",
    &[
      ("system.ltx", "#include \"parts\\a.ltx\"\n"),
      ("parts/a.ltx", "#include \"b.ltx\"\n[a]\n"),
      ("parts/b.ltx", "#include \"..\\parts\\a.ltx\"\n[b]\n"),
      ("own.ltx", "#include \"own.ltx\"\n"),
    ],
  );

  // Its path is longer on each turn, so no config is met twice.
  let error: String = dump_full(&root, "system.ltx")
    .expect_err("a loop of two configs to be refused")
    .to_string();

  assert!(error.contains("more than 64 configs include one another"), "{error}");

  let error: String = dump_full(&root, "own.ltx")
    .expect_err("a config including itself to be refused")
    .to_string();

  assert!(error.contains("Include cycle: "), "{error}");
}

#[test]
fn refuses_a_config_that_too_many_paths_of_includes_reach() {
  // Each level includes both configs of the next, so the paths to a config double with every level.
  let levels: Vec<(String, String)> = (0..30)
    .flat_map(|level| {
      let next: usize = level + 1;

      ["a", "b"].map(|it| {
        (
          format!("{it}{level}.ltx"),
          format!("#include \"a{next}.ltx\"\n#include \"b{next}.ltx\"\n"),
        )
      })
    })
    .chain(["a30.ltx", "b30.ltx"].map(|it| (String::from(it), String::new())))
    .collect();
  let files: Vec<(&str, &str)> = levels
    .iter()
    .map(|(name, text)| (name.as_str(), text.as_str()))
    .collect();

  let error: String = dump_full(&tree("include_paths", &files), "a0.ltx")
    .expect_err("the config to be refused")
    .to_string();

  assert!(error.contains("it is included more than 1000 times"), "{error}");
}

#[test]
fn a_later_parent_wins_over_an_earlier_one_and_own_keys_win_over_both() -> XrfResult {
  let ltx: Ltx = Ltx::read_from_str(
    "[first]\nshared = first\nonly_first = 1\n\n[second]\nshared = second\nonly_second = 2\n\n[child]:first,second\nshared = own\n",
  )?
  .into_inherited()?;

  assert_dump(
    &dump(&ltx),
    "[first]
  shared = first
  only_first = 1
[second]
  shared = second
  only_second = 2
[child]
  shared = own
  only_first = 1
  only_second = 2
",
  );

  Ok(())
}

#[test]
fn keeps_a_declared_parent_list_out_of_the_resolved_section() -> XrfResult {
  let parsed: Ltx = Ltx::read_from_str("[parent]\na = 1\n\n[child]:parent\nb = 2\n")?;

  assert_eq!(parsed.section("child").expect("child").inherited, vec!["parent"]);

  let resolved: Ltx = parsed.into_inherited()?;

  assert!(resolved.section("child").expect("child").inherited.is_empty());

  Ok(())
}

#[test]
fn honours_the_header_directive_that_skips_inheritance() -> XrfResult {
  let ltx: Ltx = Ltx::read_from_str("; @xrf-ltx skip-inheritance\n[child]:missing\nvalue = 1\n")?.into_inherited()?;

  // The parent stays declared and unresolved, so a file naming a section declared elsewhere is readable on its own.
  assert_eq!(ltx.section("child").expect("child").inherited, vec!["missing"]);

  Ok(())
}

#[test]
fn trims_keys_values_and_inline_comments() -> XrfResult {
  let ltx: Ltx =
    Ltx::read_from_str("[section]\n   padded_key   =    padded value   ; note\nbare_key\nempty_value =\n")?;
  let section: &Section = ltx.section("section").expect("section");

  assert_eq!(section.get("padded_key"), Some("padded value"));
  assert_eq!(section.get("bare_key"), Some(""));
  assert_eq!(section.get("empty_value"), Some(""));

  Ok(())
}

#[test]
fn section_names_fold_as_the_engine_folds_them() -> XrfResult {
  let ltx: Ltx = Ltx::read_from_str("[Weapon]\nammo = 5\n[child]:WEAPON\n")?.into_inherited()?;

  assert_eq!(ltx.sections().collect::<Vec<_>>(), ["weapon", "child"]);
  assert_eq!(ltx.get_from("WEAPON", "ammo"), Some("5"));
  assert_eq!(
    ltx.get_from("child", "ammo"),
    Some("5"),
    "the parent found in another case"
  );
  assert!(Ltx::read_from_str("[Weapon]\n[weapon]\n").is_err());

  let mut deleted: Ltx = ltx;

  assert!(deleted.delete("WEAPON").is_some(), "deleted as it is found");
  assert!(!deleted.has_section("weapon"));

  Ok(())
}

#[test]
fn a_value_is_cut_at_a_comment_as_the_engine_cuts_it() -> XrfResult {
  let ltx: Ltx = Ltx::read_from_str(
    "[section]\nno_space = a;b\nspaced = value ; dropped\nquoted = \"a;b\"\nslashes = 1 // note\nslash = a/b\n\
     quoted_slashes = \"http://x\"\nsemicolon_first = a ; b // c\nslashes_first = a // b ; c\n\
     slash_then_semicolon = a/b ; c\nslash_then_slashes = a/b // c\n",
  )?;
  let section: &Section = ltx.section("section").expect("section");

  assert_eq!(section.get("no_space"), Some("a"));
  assert_eq!(section.get("spaced"), Some("value"));
  assert_eq!(section.get("quoted"), Some("\"a;b\""));
  assert_eq!(section.get("slashes"), Some("1"));
  assert_eq!(section.get("slash"), Some("a/b"));
  assert_eq!(section.get("quoted_slashes"), Some("\"http://x\""));
  assert_eq!(section.get("semicolon_first"), Some("a"));
  assert_eq!(section.get("slashes_first"), Some("a"));
  // Only the first `/` counts: past a lone one, a `;` still cuts and a `//` does not.
  assert_eq!(section.get("slash_then_semicolon"), Some("a/b"));
  assert_eq!(section.get("slash_then_slashes"), Some("a/b // c"));

  Ok(())
}

#[test]
fn reads_and_writes_windows_1251_bytes_unchanged() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("ltx_contract/encoding")?;

  // Cyrillic in Windows-1251, as shipped configs carry it.
  let path: PathBuf = root.join("cyrillic.ltx");
  let contents: Vec<u8> = [
    b"[section]\r\nname = ".as_slice(),
    &[0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2],
    b"\r\n",
  ]
  .concat();

  xrf_fs::write(&path, &contents)?;

  let ltx: Ltx = Ltx::read_from_path(&path)?;

  assert_eq!(ltx.section("section").expect("section").get("name"), Some("Привет"));

  let round_tripped: PathBuf = root.join("round_tripped.ltx");

  ltx.write_to_path(&round_tripped)?;

  assert_eq!(xrf_fs::read(&round_tripped)?, contents);

  Ok(())
}

#[test]
fn refuses_a_value_that_windows_1251_cannot_hold() {
  let mut ltx: Ltx = Ltx::new();

  ltx.with_section("section").set("key", "日本語");

  assert!(
    ltx
      .write_to_path(GeneratedResources::path("ltx_contract/refused.ltx"))
      .is_err()
  );
}

#[test]
fn names_the_line_a_statement_that_does_not_parse_is_written_on() {
  // An unterminated header is found at the end of its line, past the break, yet the error names where it starts.
  let with_newline: String = Ltx::read_from_str("[first]\nvalue = 1\n[broken\n")
    .expect_err("a section header with no closing bracket to be refused")
    .to_string();

  assert!(with_newline.contains("3:1"), "{with_newline}");

  let at_eof: String = Ltx::read_from_str("[first]\nvalue = 1\n[broken")
    .expect_err("a section header with no closing bracket to be refused")
    .to_string();

  assert!(at_eof.contains("3:1"), "{at_eof}");
}

#[test]
fn records_the_path_and_directory_a_file_was_read_from() -> XrfResult {
  let root: PathBuf = tree("recorded_paths", &[("nested\\config.ltx", "[section]\n")]);
  let path: PathBuf = root.join("nested/config.ltx");
  let ltx: Ltx = Ltx::read_from_path(&path)?;

  assert_eq!(ltx.path.as_deref(), Some(path.as_path()));
  assert_eq!(ltx.directory.as_deref(), Some(root.join("nested").as_path()));

  Ok(())
}

#[test]
fn keeps_the_authored_order_of_sections_and_of_fields_within_them() -> XrfResult {
  let ltx: Ltx = Ltx::read_from_str("[zebra]\nz = 1\na = 2\n\n[alpha]\nm = 3\nb = 4\n")?;

  assert_eq!(ltx.sections().collect::<Vec<&str>>(), vec!["zebra", "alpha"]);
  assert_eq!(
    ltx
      .section("zebra")
      .expect("zebra")
      .iter()
      .map(|(key, _)| key)
      .collect::<Vec<&str>>(),
    vec!["z", "a"]
  );

  Ok(())
}

#[test]
fn an_already_canonical_file_is_reported_as_formatted() -> XrfResult {
  let canonical: &str = "; note\r\n#include \"other.ltx\"\r\nroot = 1\r\n\r\n[section]\r\nkey = value\r\n";

  assert!(Ltx::is_formatted(canonical.as_bytes())?);
  assert!(!Ltx::is_formatted(b"[section]\nkey=value\n")?);

  Ok(())
}

#[test]
fn an_empty_document_holds_no_sections_at_all() -> XrfResult {
  // Reading the root section of an empty file finds none; only writing creates it.
  let mut ltx: Ltx = Ltx::read_from_str("")?;

  assert_eq!(ltx.len(), 0);
  assert!(!ltx.has_section(ROOT_SECTION));
  assert!(ltx.root_section().is_none());

  assert!(ltx.root_section_mut().is_empty());
  assert!(ltx.has_section(ROOT_SECTION));

  Ok(())
}

#[test]
fn a_root_field_creates_the_nameless_section() -> XrfResult {
  let ltx: Ltx = Ltx::read_from_str("root_field = 1\n")?;

  assert_eq!(ltx.sections().collect::<Vec<&str>>(), vec![ROOT_SECTION]);
  assert_eq!(ltx.get_from(ROOT_SECTION, "root_field"), Some("1"));

  Ok(())
}

// `CInifile::Load` silently drops `= value`; xrf refuses it.
#[test]
fn refuses_a_field_line_without_a_name() {
  for text in ["[s]\n= 1\nx = 2\n", "[s]\n  =  \n"] {
    assert!(Ltx::read_from_str(text).is_err(), "{text:?}");
    assert!(
      crate::binding::LtxRecordReader::read_str(text, |_| Ok(())).is_err(),
      "{text:?}"
    );
  }
}
