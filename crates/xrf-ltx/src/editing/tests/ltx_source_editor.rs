//! What an edit of a file's text changes, and that nothing else of it moves.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::editing::LtxSourceEditor;

const WEAPONS: &str = "; weapons\r\n\
  #include \"base.ltx\"\r\n\
  \r\n\
  [wpn_a]:identity ; the first\r\n\
  \x20 cost        = 10 ; roubles\r\n\
  \x20 inv_weight\t= 3.5\r\n\
  \x20 empty       =\r\n\
  \x20 bare\r\n\
  ; cost = 12\r\n\
  \r\n\
  [wpn_b]\r\n\
  cost=20";

fn edit(text: &str, change: impl FnOnce(&mut LtxSourceEditor) -> XrfResult) -> String {
  let mut editor: LtxSourceEditor = LtxSourceEditor::new(text).expect("the text parses");

  change(&mut editor).expect("the edit is taken");

  editor.get_text()
}

#[test]
fn a_value_changes_in_its_line_alone() {
  let edited: String = edit(WEAPONS, |editor| {
    editor.set("WPN_A", "cost", "15")?;
    editor.set("wpn_a", "inv_weight", "4")?;
    editor.set("wpn_a", "empty", "full")?;
    editor.set("wpn_a", "bare", "dressed")?;
    editor.set("wpn_b", "cost", "")
  });

  assert_eq!(
    edited,
    WEAPONS
      .replace("= 10 ; roubles", "= 15 ; roubles")
      .replace("= 3.5", "= 4")
      .replace("=\r\n", "= full\r\n")
      .replace("bare", "bare = dressed")
      .replace("cost=20", "cost=")
  );
}

#[test]
fn a_new_field_follows_the_last_of_its_section_laid_out_as_it_is() {
  let aligned: &str = "[a]\n  cost        = 10\n; note\n\n[b]\nx = 1\n";

  assert_eq!(
    edit(aligned, |editor| editor.set("a", "icon", "icon_a")),
    "[a]\n  cost        = 10\n  icon        = icon_a\n; note\n\n[b]\nx = 1\n"
  );
  assert_eq!(
    edit("[a]\nvisual = a.ogf\n", |editor| editor.set("a", "icon", "icon_a")),
    "[a]\nvisual = a.ogf\nicon = icon_a\n"
  );
  assert_eq!(
    edit("[a]", |editor| editor.set("a", "icon", "icon_a")),
    "[a]\r\nicon = icon_a\r\n"
  );
}

#[test]
fn a_section_is_added_at_the_end_or_takes_the_fields_given() {
  let fields: [(String, String); 2] =
    [("yaw", "60"), ("look", "neutral")].map(|(key, value)| (key.into(), value.into()));
  let added: String = edit("[a]\r\nx = 1", |editor| editor.set_section("icon_a", &fields));

  assert_eq!(added, "[a]\r\nx = 1\r\n\r\n[icon_a]\r\nyaw = 60\r\nlook = neutral\r\n");
  assert_eq!(edit(&added, |editor| editor.set_section("icon_a", &fields)), added);

  assert_eq!(
    edit(
      "[icon_a]\r\nyaw = 5 ; from the left\r\nrim_angle = 3\r\n\r\n[b]\r\nrim_angle = 4\r\n",
      |editor| { editor.set_section("icon_a", &fields) }
    ),
    "[icon_a]\r\nyaw = 60 ; from the left\r\nlook = neutral\r\n\r\n[b]\r\nrim_angle = 4\r\n"
  );
}

#[test]
fn what_would_not_read_back_is_refused() {
  assert!(LtxSourceEditor::new("[broken\r\n").is_err());

  let mut editor: LtxSourceEditor = LtxSourceEditor::new(WEAPONS).expect("the text parses");

  assert!(editor.set("wpn_c", "cost", "1").is_err());
  assert!(editor.set("wpn_a", "cost", "1 ; dear").is_err());
  assert!(editor.set("identity", "cost", "1").is_err());
  assert_eq!(editor.get_text(), WEAPONS);
}

#[test]
fn a_field_added_is_there_to_change_and_moves_no_other_section() {
  assert_eq!(
    edit("[a]\nx = 1\n\n[b]\nx = 2\n", |editor| {
      editor.set("a", "y", "3")?;
      editor.set("b", "x", "4")?;
      editor.set("a", "y", "5")?;
      editor.set_section("c", &[(String::from("z"), String::from("6"))])?;
      editor.set("c", "z", "7")
    }),
    "[a]\nx = 1\ny = 5\n\n[b]\nx = 4\n\n[c]\nz = 7\n"
  );
}

// The parser ends a statement at a lone `\r`, so what follows is a field of its own.
#[test]
fn a_lone_return_parts_two_fields() {
  assert_eq!(
    edit("[a]\nx = 1\ry = 2\n", |editor| editor.set("a", "y", "3")),
    "[a]\nx = 1\ry = 3\n"
  );
  assert_eq!(
    edit("[a]\rx = 1\r[b]\r", |editor| editor.set("a", "y", "2")),
    "[a]\rx = 1\ry = 2\r\n[b]\r"
  );
}

#[test]
fn a_patch_header_is_no_section_of_the_file() {
  let mut editor: LtxSourceEditor = LtxSourceEditor::new("![a]\nx = 1\n").expect("the text parses");

  assert!(editor.set("a", "x", "2").is_err());
}

#[test]
fn a_line_that_would_read_as_another_statement_is_refused() {
  const TEXT: &str = "[a]\npath = x // drawn\n!gone\n";

  let mut editor: LtxSourceEditor = LtxSourceEditor::new(TEXT).expect("the text parses");

  for key in [
    "", " padded", "a = b", "; a", "// a", "[b]", "!a", ">a", "#include", "a\nb",
  ] {
    assert!(editor.set("a", key, "1").is_err(), "{key:?} is no field's name");
  }

  // Only the first `/` of a line can start a comment, so the one there would be read into the value.
  assert!(editor.set("a", "path", "y/z").is_err());
  // The line deletes the field, and would delete it still.
  assert!(editor.set("a", "gone", "1").is_err());

  for section in ["", "b]:a", "b\n[c", "b]"] {
    assert!(
      editor.set_section(section, &[]).is_err(),
      "{section:?} is no section's name"
    );
  }

  assert_eq!(editor.get_text(), TEXT);
}

#[test]
fn a_section_refused_one_field_keeps_them_all() {
  const TEXT: &str = "[a]\nx = 1\ny = 2\n";

  let fields: [(String, String); 2] = [("z", "3"), ("x", "4 ; more")].map(|(key, value)| (key.into(), value.into()));
  let mut editor: LtxSourceEditor = LtxSourceEditor::new(TEXT).expect("the text parses");

  assert!(editor.set_section("a", &fields).is_err());
  assert!(editor.set_section("b", &fields).is_err());
  assert_eq!(editor.get_text(), TEXT);
}

// The parser reads a `//` line as a field with no name.
#[test]
fn a_comment_of_slashes_is_no_field() {
  let fields: [(String, String); 1] = [(String::from("x"), String::from("2"))];

  assert_eq!(
    edit("[a]\nx = 1\ny = 1\n  // note\n", |editor| editor
      .set_section("a", &fields)),
    "[a]\nx = 2\n  // note\n"
  );
  assert_eq!(
    edit("[a]\nx = 1\n  // note\n", |editor| editor.set("a", "y", "2")),
    "[a]\nx = 1\ny = 2\n  // note\n"
  );
}

#[test]
fn a_field_is_removed_by_its_lines_alone() {
  assert_eq!(
    edit("[A]\n; note\nx = 1 ; one\ny = 2\nx = 3\n\n[b]:a\nx = 4\n", |editor| {
      assert!(editor.has_section("a") && !editor.has_section("c"));
      assert!(editor.is_inheriting("B") && !editor.is_inheriting("a"));
      assert!(editor.remove("c", "x").is_err());

      editor.remove("b", "y")?;
      editor.remove("a", "x")
    }),
    "[A]\n; note\ny = 2\n\n[b]:a\nx = 4\n"
  );
}

#[test]
fn a_file_is_written_back_in_the_bytes_it_was_read_from() -> XrfResult {
  let path: PathBuf = GeneratedResources::path("ltx_source_editor/encoded.ltx");
  // `; \u{446}` in Windows-1251, which is no UTF-8.
  let written: &[u8] = b"[a]\n; \xf6\nx = 1\n";

  xrf_fs::create_dir_all(path.parent().expect("a directory"))?;
  xrf_fs::write(&path, written)?;

  let mut editor: LtxSourceEditor = LtxSourceEditor::read_from_path(&path)?;

  editor.set("a", "x", "2")?;
  editor.write_to_path(&path)?;

  assert_eq!(xrf_fs::read(&path)?, b"[a]\n; \xf6\nx = 2\n");

  Ok(())
}

#[test]
fn a_section_added_after_another_stands_above_the_comment_of_the_next() {
  const TEXT: &str = "[a]\nx = 1\n; about x\n\n; about b\n[b]\ny = 2\n";

  assert_eq!(
    edit(TEXT, |editor| {
      editor.add_section_after("a", "a.part")?;
      editor.set("a.part", "z", "3")?;
      editor.set("b", "y", "4")
    }),
    "[a]\nx = 1\n; about x\n\n[a.part]\nz = 3\n\n; about b\n[b]\ny = 4\n"
  );
  assert_eq!(
    edit("[a]\nx = 1\n; about x", |editor| editor.add_section_after("a", "b")),
    "[a]\nx = 1\n; about x\r\n\r\n[b]\r\n".replace("\r\n", "\n")
  );

  // An include is no comment of what follows it, so it stays where it was read.
  assert_eq!(
    edit("[a]\nx = 1\n\n#include \"c.ltx\"\n[b]\n", |editor| editor
      .add_section_after("a", "d")),
    "[a]\nx = 1\n\n#include \"c.ltx\"\n\n[d]\n\n[b]\n"
  );

  let mut editor: LtxSourceEditor = LtxSourceEditor::new(TEXT).expect("the text parses");

  assert!(editor.add_section_after("a", "B").is_err());
  assert!(editor.add_section_after("c", "d").is_err());
  assert_eq!(editor.get_text(), TEXT);
}

#[test]
fn an_empty_section_goes_and_its_comments_stay() {
  assert_eq!(
    edit("[a]\nx = 1\n\n[b]\ny = 2\n\n; about c\n[c]\nz = 3\n", |editor| {
      assert!(editor.remove_empty_section("b").is_err());

      editor.remove("b", "y")?;
      editor.remove_empty_section("b")?;
      editor.set("c", "z", "4")
    }),
    "[a]\nx = 1\n\n; about c\n[c]\nz = 4\n"
  );
  assert_eq!(
    edit("[a]\nx = 1\n\n[b]\n", |editor| editor.remove_empty_section("b")),
    "[a]\nx = 1\n"
  );
}
