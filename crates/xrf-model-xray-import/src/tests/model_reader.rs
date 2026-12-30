use xray_ogf::{OgfDescriptionChunk, OgfDescriptionTimeWidth};
use xrf_model_definition::ModelProvenance;

use crate::definition::model_reader::ModelReader;

#[test]
fn keeps_who_made_a_model_and_not_what_converted_it() {
  let mut description: OgfDescriptionChunk = OgfDescriptionChunk {
    source_file: String::from("x:\\ak74.object"),
    convertor: String::from("xrOGF"),
    built_at: 1_201_600_000,
    creator: String::from(" Someone "),
    created_at: 1_201_600_000,
    editor: String::new(),
    edited_at: 0,
    time_width: OgfDescriptionTimeWidth::Narrow,
  };

  assert_eq!(
    ModelReader::read_provenance(&description),
    ModelProvenance {
      source: Some(String::from("x:\\ak74.object")),
      created_by: Some(String::from("Someone")),
      created: Some(String::from("2008-01-29")),
      edited_by: None,
      edited: None,
    }
  );

  description.source_file = String::from("convert");
  description.created_at = u64::MAX;

  let read: ModelProvenance = ModelReader::read_provenance(&description);

  assert_eq!((read.source, read.created), (None, None));
}

#[test]
fn ends_user_data_at_the_first_zero() {
  assert_eq!(
    ModelReader::read_user_data("[a]\r\nb = 1\0rest").as_deref(),
    Some("[a]\r\nb = 1")
  );
  assert_eq!(ModelReader::read_user_data("\r\n\0"), None);
}
