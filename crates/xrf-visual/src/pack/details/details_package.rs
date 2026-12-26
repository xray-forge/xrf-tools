use crate::data::details::details_description::DetailsDescription;

/// Packed grass of a level: its description and its buffer.
#[derive(Debug)]
pub struct DetailsPackage {
  pub description: DetailsDescription,
  pub buffer: Vec<u8>,
}
