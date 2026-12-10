// Two variants reading one text: parsing would always answer the first, so the second never comes back as written.
use xrf_enum_derive::EnumFromStr;

#[derive(EnumFromStr)]
enum Language {
  #[display("eng")]
  English,
  #[display("ENG")]
  Shouted,
}

fn main() {}
