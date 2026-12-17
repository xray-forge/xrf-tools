//! What an edit of a file's text changes, and that nothing else of it moves.

use xrf_error::XrfResult;

use crate::document::LtxSourceEditor;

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
  assert!(editor.has_section("wpn_b").expect("the text parses"));
  assert!(!editor.has_section("identity").expect("the text parses"));
  assert_eq!(editor.get_text(), WEAPONS);
}
