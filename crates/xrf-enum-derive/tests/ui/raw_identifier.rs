use std::str::FromStr;

use xrf_enum_derive::{EnumDisplay, EnumFromStr};

// A variant named as a keyword is written without the `r#` that lets Rust spell it.
#[allow(non_camel_case_types)]
#[derive(Debug, PartialEq, EnumDisplay, EnumFromStr)]
enum Keyword {
  r#type,
}

fn main() {
  assert_eq!(Keyword::r#type.to_string(), "type");
  assert_eq!(Keyword::from_str("type").ok(), Some(Keyword::r#type));
}
