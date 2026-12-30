use xrf_ltx::LtxValue;

use crate::write::definition_text::DefinitionText;

#[test]
fn numbers_are_short_and_never_what_ltx_cannot_read() {
  let write = |number: f32| DefinitionText::create_number(number).to_string();

  assert_eq!(write(1.0 / 3.0), "0.3333");
  assert_eq!(write(-0.000_01), "0");
  assert_eq!(write(1e9), "1000000000");
  assert_eq!(write(f32::NAN), "0");
}

#[test]
fn texts_read_back_from_a_record() {
  for text in [
    "Left foot",
    "\\\\PC\\Someone",
    "a, b",
    "{x}",
    "a;b",
    "http://x",
    "k=v",
    "(",
    "",
  ] {
    let value: LtxValue = DefinitionText::create_text(text);
    let record: LtxValue = LtxValue::Record(vec![DefinitionText::create_field("name", value.clone())]);

    assert_eq!(LtxValue::parse(&record.to_string()).ok(), Some(record), "{text}");
    assert_eq!(
      LtxValue::unquote_text(&value.to_string()).map(str::to_owned),
      Ok(text.to_owned())
    );
  }

  assert_eq!(DefinitionText::create_text("a\"b\nc").to_string(), "\"a'b c\"");
}
