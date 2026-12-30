//! Lists and records read from a field's text and written back.

use xrf_error::XrfError;

use crate::Ltx;
use crate::value::{LtxValue, LtxValueField, LtxValueParser};

fn text(text: &str) -> LtxValue {
  LtxValue::Text(String::from(text))
}

fn list(items: &[&str]) -> LtxValue {
  LtxValue::List(items.iter().copied().map(text).collect())
}

fn record(fields: Vec<(&str, LtxValue)>) -> LtxValue {
  LtxValue::Record(
    fields
      .into_iter()
      .map(|(name, value)| LtxValueField {
        name: String::from(name),
        value,
      })
      .collect(),
  )
}

fn refuse(text: &str) -> (usize, String) {
  match LtxValue::parse(text) {
    Err(XrfError::Syntax { line: 1, col, message }) => (col, message),
    other => panic!("{text}: {other:?}"),
  }
}

#[test]
fn a_text_is_whole_unless_it_starts_with_a_bracket() {
  for whole in ["one, two", "wp00|a={+info}way", "\"[a]\"", "a) ]", ""] {
    assert_eq!(LtxValue::parse(whole).expect(whole), text(whole));
  }

  assert_eq!(LtxValue::parse(" [ ] ").expect("a list"), list(&[]));
}

#[test]
fn lists_and_records_nest_and_write_back_as_they_were() {
  let line: &str = "{ if = chance(0.5, night), label = \"a, ]b\", spawn = { at = [1, -2.5], who = [], where =  }, \
                    pairs = [[a, b], { c = d == e }] }";
  let value: LtxValue = LtxValue::parse(line).expect("a record");

  assert_eq!(
    value,
    record(vec![
      ("if", text("chance(0.5, night)")),
      ("label", text("\"a, ]b\"")),
      (
        "spawn",
        record(vec![
          ("at", list(&["1", "-2.5"])),
          ("who", list(&[])),
          ("where", text(""))
        ])
      ),
      (
        "pairs",
        LtxValue::List(vec![list(&["a", "b"]), record(vec![("c", text("d == e"))])])
      ),
    ])
  );
  assert_eq!(value.to_string(), line);
  assert_eq!(
    LtxValue::parse("{if=chance(0.5, night),label=a}")
      .expect("dense")
      .to_string(),
    "{ if = chance(0.5, night), label = a }"
  );
}

#[test]
fn a_list_has_the_same_items_with_brackets_and_without() {
  for (items, expected) in [
    ("", list(&[])),
    ("one", list(&["one"])),
    (
      "one , \"two, three\", four(5, 6)",
      list(&["one", "\"two, three\"", "four(5, 6)"]),
    ),
  ] {
    let bare: Vec<LtxValue> = text(items).to_items().expect(items).into_owned();

    assert_eq!(LtxValue::List(bare), expected);
    assert_eq!(LtxValue::parse(&format!("[{items}]")).expect(items), expected);
  }

  for refused in ["one,, two", "one,", "one]", "\"one", "one(2"] {
    assert!(text(refused).to_items().is_err(), "{refused}");
    assert!(LtxValue::parse(&format!("[{refused}]")).is_err(), "{refused}");
  }
}

#[test]
fn a_value_that_does_not_parse_is_refused_at_its_character() {
  for (value, col, expected) in [
    ("{+info} 4, 2", 2, "is a condition list"),
    ("{ }", 3, "holds no field"),
    ("{ a = b", 8, "lacks a '}'"),
    ("[a, b", 6, "lacks a ']'"),
    ("{ a = [b, c }", 13, "has a '}' that closes nothing"),
    ("{ a = b, }", 10, "has a comma with nothing beside it"),
    ("[a, , b]", 5, "has a comma with nothing beside it"),
    ("{ a = b, c }", 10, "holds 'c' with no '='"),
    ("{ a = b, = c }", 10, "has a '=' with no name"),
    ("{ [a, b] }", 3, "has a '[' where a field's name belongs"),
    ("{ {a = b} }", 3, "has a '{' where a field's name belongs"),
    ("{ a = b) }", 8, "has a ')' that closes nothing"),
    ("{ a = b(c }", 11, "lacks a ')'"),
    ("{ a = \"b }", 11, "leaves a quote open"),
    ("{ a = b[1] }", 8, "has a '[' inside a text, which takes quotes"),
    ("{ a = [b] c }", 11, "has 'c' where a comma belongs"),
    ("[old] bread", 7, "has 'bread' after its closing bracket"),
    // The column counts characters, not bytes.
    ("[ы, ю] я", 8, "has 'я' after its closing bracket"),
  ] {
    let (at, message) = refuse(value);

    assert!(message.starts_with(expected), "{value}: {message}");
    assert_eq!(at, col, "{value}: {message}");
  }
}

#[test]
fn a_value_nested_past_the_limit_is_refused_and_not_followed() {
  let nest = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));

  assert!(LtxValue::parse(&nest(LtxValueParser::MAX_DEPTH)).is_ok());
  assert_eq!(
    refuse(&nest(100_000)),
    (
      LtxValueParser::MAX_DEPTH + 1,
      String::from("nests more than 16 lists and records")
    )
  );
}

#[test]
fn a_text_is_quoted_only_where_it_would_start_a_list_or_a_record() {
  for content in ["[old] bread", "{rare}", "[a]", " [a]"] {
    let quoted: String = LtxValue::quote_text(content).into_owned();

    assert_eq!(quoted, format!("\"{content}\""));
    assert_eq!(LtxValue::parse(&quoted).expect(content), text(&quoted));
  }

  for content in ["old [bread]", "a, b", "\"[a]\"", "[a] \"b\"", ""] {
    assert_eq!(LtxValue::quote_text(content), content);
  }
}

#[test]
fn a_text_loses_the_one_pair_of_quotes_around_it() {
  for (written, expected) in [("\"a, [b]; c\"", "a, [b]; c"), ("a, b", "a, b"), ("\"\"", ""), ("", "")] {
    assert_eq!(LtxValue::unquote_text(written), Ok(expected));
  }

  for written in ["\"", "\"a", "a\"", "\"a\", \"b\"", "a \"b\""] {
    assert!(LtxValue::unquote_text(written).is_err(), "{written}");
  }
}

#[test]
fn a_config_keeps_every_value_as_text() {
  let config: Ltx = Ltx::read_from_str("[a]\nb = {+info} 4, 2\nc = [old] bread\n").expect("a config");

  assert_eq!(config.get_from("a", "b"), Some("{+info} 4, 2"));
  assert_eq!(config.get_from("a", "c"), Some("[old] bread"));
}
