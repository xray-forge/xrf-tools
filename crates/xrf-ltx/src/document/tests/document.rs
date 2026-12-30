//! Statements a document records, and their standard lowering.

use xrf_error::XrfResult;

use crate::dialect::{LtxStandardDialect, LtxTextInterner};
use crate::document::{LtxCheck, LtxDocument, LtxItem, LtxItemKind};
use crate::ltx::Ltx;

fn lower(document: &LtxDocument) -> XrfResult<Ltx> {
  LtxStandardDialect::lower_with(document, &mut LtxTextInterner::default())
}

fn outline(document: &LtxDocument) -> Vec<String> {
  document
    .get_items()
    .iter()
    .map(|item| match &item.kind {
      LtxItemKind::Comment { text } => format!("{} comment {text}", item.span.line),
      LtxItemKind::Include { path, .. } => format!("{} include {path}", item.span.line),
      LtxItemKind::Section {
        name,
        operation,
        parents,
        ..
      } => format!(
        "{} section {}{name}{}",
        item.span.line,
        operation.as_prefix(),
        if parents.is_empty() {
          String::new()
        } else {
          format!(":{}", parents.join(","))
        }
      ),
      LtxItemKind::Key {
        name, operation, value, ..
      } => format!(
        "{} key {}{name}={}",
        item.span.line,
        operation.as_prefix(),
        value.as_deref().unwrap_or("<none>")
      ),
    })
    .collect()
}

#[test]
fn records_every_statement_with_the_line_it_was_written_on() -> XrfResult {
  let document: LtxDocument = Ltx::read_document_from_str(
    "; leading note\n#include \"other.ltx\"\nroot_key = 1\n\n[section]:parent\nkey = value ; trailing\nbare\n",
  )?;

  assert_eq!(
    outline(&document),
    vec![
      "1 comment leading note",
      "2 include other.ltx",
      "3 key root_key=1",
      "5 section section:parent",
      "6 key key=value",
      "7 key bare=<none>",
    ]
  );

  Ok(())
}

#[test]
fn a_line_opening_with_two_slashes_is_a_comment() -> XrfResult {
  let document: LtxDocument =
    Ltx::read_document_from_str("// top\n[s]\n  // x = 1 ; \"kept\n//\n/// more\n/ one\ncost = 1\n")?;

  assert_eq!(
    outline(&document),
    vec![
      "1 comment top",
      "2 section s",
      "3 comment x = 1 ; \"kept",
      "4 comment ",
      "5 comment / more",
      "6 key / one=<none>",
      "7 key cost=1",
    ]
  );

  let formatted: String = document.to_formatted()?;

  assert_eq!(
    formatted,
    "; top\r\n\r\n[s]\r\n; x = 1 ; \"kept\r\n;\r\n; / more\r\n/ one\r\ncost = 1\r\n"
  );
  assert_eq!(Ltx::format_from_str(&formatted)?, formatted);

  Ok(())
}

#[test]
fn a_gap_between_spans_is_how_a_blank_run_is_recorded() -> XrfResult {
  let document: LtxDocument = Ltx::read_document_from_str("[first]\n\n\n\n[second]\n")?;
  let lines: Vec<u32> = document.get_items().iter().map(|item| item.span.line).collect();

  // Three blank lines are the distance from line 1 to line 5.
  assert_eq!(lines, vec![1, 5]);

  Ok(())
}

#[test]
fn the_document_accepts_dltx_syntax_that_standard_lowering_refuses() -> XrfResult {
  let patch: &str =
    "![wpn_ak74]\n!cost\n>ammo_class = ammo_new\n<ammo_class = ammo_old\n\n!![wpn_dropped]\n\n@[wpn_new]\ncost = 1\n";
  let document: LtxDocument = Ltx::read_document_from_str(patch)?;

  // A prefix becomes an operation rather than part of a name.
  assert_eq!(
    outline(&document),
    vec![
      "1 section !wpn_ak74",
      "2 key !cost=<none>",
      "3 key >ammo_class=ammo_new",
      "4 key <ammo_class=ammo_old",
      "6 section !!wpn_dropped",
      "8 section @wpn_new",
      "9 key cost=1",
    ]
  );

  let error: String = lower(&document)
    .expect_err("standard lowering to refuse a patch file")
    .to_string();

  assert!(error.contains("needs the dltx dialect"), "{error}");
  assert!(error.contains("--dltx"), "{error}");
  assert!(error.contains("![wpn_ak74]"), "{error}");

  Ok(())
}

#[test]
fn every_patch_operation_is_reported_where_it_was_written() -> XrfResult {
  for (statement, expected) in [
    ("!cost = 1\n", "field '!cost'"),
    (">ammo = a\n", "field '>ammo'"),
    ("<ammo = a\n", "field '<ammo'"),
    ("![section]\n", "section '![section]'"),
    ("@[section]\n", "section '@[section]'"),
    ("!![section]\n", "section '!![section]'"),
  ] {
    let error: String = lower(&Ltx::read_document_from_str(statement)?)
      .expect_err("standard lowering to refuse a patch operation")
      .to_string();

    assert!(error.contains(expected), "{statement} gave {error}");
    assert!(error.contains("1:1"), "{statement} gave {error}");
  }

  Ok(())
}

#[test]
fn a_plain_section_named_like_a_patch_target_is_not_an_operation() -> XrfResult {
  // Only a leading prefix is an operation; condlist values use `!` inside.
  let document: LtxDocument = Ltx::read_document_from_str("[section]\ncondition = {!actor_in_zone} true\n")?;

  assert!(!document.get_items().iter().any(LtxItem::is_patch_operation));
  assert_eq!(
    lower(&document)?.get_from("section", "condition"),
    Some("{!actor_in_zone} true")
  );

  Ok(())
}

#[test]
fn one_parse_answers_resolution_formatting_and_the_include_list() -> XrfResult {
  let contents: &str = "; note\n#include \"a.ltx\"\n#include \"b.ltx\"\n\n[section]\nkey=value\n";
  let document: LtxDocument = Ltx::read_document_from_str(contents)?;

  assert_eq!(document.list_included(), vec!["a.ltx", "b.ltx"]);
  assert_eq!(
    document.to_formatted()?,
    "; note\r\n#include \"a.ltx\"\r\n#include \"b.ltx\"\r\n\r\n[section]\r\nkey = value\r\n"
  );
  assert_eq!(lower(&document)?.get_from("section", "key"), Some("value"));

  assert_eq!(document.to_formatted()?, Ltx::format_from_str(contents)?);

  Ok(())
}

#[test]
fn formatting_keeps_a_quoted_semicolon_in_the_value() -> XrfResult {
  // The engine keeps a `;` inside the line's first quote pair, so a rewrite to `"a ; b"` would change the value read.
  assert_eq!(
    Ltx::format_from_str("[s]\nx=\"a;b\" ; note\ny = 1 // note\n")?,
    "[s]\r\nx = \"a;b\" ; note\r\ny = 1 ; note\r\n"
  );

  Ok(())
}

#[test]
fn formatting_refuses_a_value_leaving_a_quote_open_naming_its_section_and_key() -> XrfResult {
  let mut document: LtxDocument = Ltx::read_document_from_str("[s]\nx = a\n")?;

  for item in &mut document.items {
    if let LtxItemKind::Key { value, .. } = &mut item.kind {
      *value = Some(Box::from("\"a"));
    }
  }

  assert_eq!(
    document.to_formatted().expect_err("an open quote").to_string(),
    "Invalid error: Value of 'x' in section 's' leaves a quote open, which no reader takes back"
  );

  Ok(())
}

#[test]
fn formatting_refuses_to_lose_text_naming_the_line() {
  assert_eq!(
    Ltx::format_from_str("[s]\nx=1\n\n#include base \"a.ltx\" ; note\n")
      .expect_err("a word the rendering drops")
      .to_string(),
    "Invalid error: Formatting would change the text of line 4 from '#include base \"a.ltx\" ; note' to \
     '#include \"a.ltx\" ; note'"
  );

  for (source, formatted) in [
    ("a = 1 // why\n", "a = 1\r\n"),
    ("a = 1\nb = 2\n", "a = 1\r\n"),
    ("a = 1\nb = 2\n", "b = 2\r\na = 1\r\n"),
    ("a = мова\n", "a = мов\r\n"),
    ("a = \"b\"\n", "a = b\r\n"),
    ("a = b, c\n", "a = b c\r\n"),
  ] {
    assert!(
      LtxDocument::ensure_text_kept(source, formatted).is_err(),
      "{source:?} as {formatted:?}"
    );
  }
}

#[test]
fn formatting_may_change_spacing_and_the_signs_around_text() -> XrfResult {
  for source in [
    "[a]:b, ,c,\n",
    "![a]:b,,c\n>d=e,,f\n",
    "[a]:\n",
    "[a]caption // note\n",
    "x=1;\ny = ; note\r// z\n",
    "\u{a0}\n#include(\"a.ltx\")//why\n",
    "#include \"a.ltx\n",
  ] {
    Ltx::format_from_str(source)?;
  }

  Ok(())
}

#[test]
fn formatting_a_patch_file_keeps_its_prefixes_outside_the_brackets() -> XrfResult {
  let document: LtxDocument = Ltx::read_document_from_str("![wpn_ak74]:base\n!cost\n>ammo_class=a,b\n")?;

  // `![x]` must not become `[!x]`.
  assert_eq!(
    document.to_formatted()?,
    "![wpn_ak74]:base\r\n!cost\r\n>ammo_class = a,b\r\n"
  );

  Ok(())
}

#[test]
fn a_document_carries_no_line_text_unless_it_is_asked_to() -> XrfResult {
  let contents: &str = "  [section]\n\tkey   =   value\n";

  assert!(Ltx::read_document_from_str(contents)?.get_source_lines().is_empty());

  let preserved: LtxDocument = Ltx::read_document_from_str_preserving_source(contents)?;

  assert_eq!(
    preserved
      .get_source_lines()
      .iter()
      .map(Box::as_ref)
      .collect::<Vec<&str>>(),
    vec!["  [section]", "\tkey   =   value"]
  );

  Ok(())
}

#[test]
fn preserved_lines_rebuild_the_file_they_came_from() -> XrfResult {
  let contents: &str = "; note\n#include \"a.ltx\"\n\n[section]:parent ; header note\n  padded   =   value  \nbare\n";
  let preserved: LtxDocument = Ltx::read_document_from_str_preserving_source(contents)?;

  // Rebuilt from the spans and the preserved text; only whitespace on a blank line is lost.
  let mut rebuilt: String = String::new();
  let mut next_line: usize = 1;

  for (item, source) in preserved.get_items().iter().zip(preserved.get_source_lines()) {
    while next_line < item.span.get_line() {
      rebuilt.push('\n');
      next_line += 1;
    }

    rebuilt.push_str(source);
    rebuilt.push('\n');
    next_line += 1;
  }

  assert_eq!(rebuilt, contents);

  Ok(())
}

#[test]
fn listing_includes_keeps_a_repeat_that_resolution_refuses() -> XrfResult {
  let contents: &str = "#include \"a.ltx\"
#include \"a.ltx\"
";

  // Only resolving refuses a repeated include; project assembly still reads the list.
  assert_eq!(
    Ltx::read_document_from_str(contents)?.list_included(),
    vec!["a.ltx", "a.ltx"]
  );
  assert!(Ltx::read_from_str(contents).is_err());

  Ok(())
}

#[test]
fn the_header_directive_is_recorded_on_the_document() -> XrfResult {
  let document: LtxDocument = Ltx::read_document_from_str("; @xrf-ltx skip-inheritance\n[child]:missing\n")?;

  assert!(document.is_check_skipped(LtxCheck::Inheritance));

  assert!(lower(&document)?.into_inherited().is_ok());

  Ok(())
}

// Every ordered triple from a pool of lines the parser reads or refuses, under each line break.
#[test]
fn reading_one_document_answers_what_lowering_its_parse_does() {
  const LINES: [&str; 27] = [
    "",
    "; note",
    "// note",
    "; @xrf-ltx skip-inheritance",
    "; @xrf-ltx skip-unknown",
    "; @xrf-ltx",
    "[a]",
    "  [b]:a, , c ; header note",
    "[a]x trailing caption",
    "k = v",
    "k =",
    "k = мова ; why",
    "bare",
    "#include \"x.ltx\"",
    "#include(\"y.LTX\") ; note",
    "![a]",
    "@[a]:b",
    "!![a]",
    "!k",
    ">k = v",
    "<k = v",
    "[unclosed",
    "[",
    "#include",
    "#include \"\"",
    "#include \"x.ini\"",
    "=",
  ];

  let mut compared: usize = 0;

  for first in LINES {
    for second in LINES {
      for third in LINES {
        for separator in ["\n", "\r\n", "\r"] {
          let contents: String = [first, second, third].join(separator);
          let streamed: XrfResult<Ltx> = Ltx::read_from_str(&contents);
          let held: XrfResult<Ltx> = Ltx::read_document_from_str(&contents).and_then(|document| lower(&document));

          match (streamed, held) {
            (Ok(streamed), Ok(held)) => {
              assert_eq!(streamed, held, "{contents:?}");
              assert_eq!(
                streamed.is_check_skipped(LtxCheck::Inheritance),
                held.is_check_skipped(LtxCheck::Inheritance),
                "{contents:?}"
              );
            }
            (Err(streamed), Err(held)) => assert_eq!(format!("{streamed:?}"), format!("{held:?}"), "{contents:?}"),
            (streamed, held) => panic!("{contents:?} read as {streamed:?}, lowered as {held:?}"),
          }

          compared += 1;
        }
      }
    }
  }

  assert_eq!(compared, 27 * 27 * 27 * 3);
}

// A parse error outranks a refusal above it.
#[test]
fn a_parse_error_below_a_refusal_is_the_one_reported() {
  let error: String = Ltx::read_from_str("[twice]\n[twice]\n[not_closed\n")
    .expect_err("neither to read")
    .to_string();

  assert!(error.contains("closing bracket"), "{error}");
  assert!(error.contains("3:1"), "{error}");

  let error: String = Ltx::read_from_str("[twice]\n[twice]\n[fine]\n")
    .expect_err("a section declared twice to be refused")
    .to_string();

  assert!(error.contains("declared twice"), "{error}");
}
