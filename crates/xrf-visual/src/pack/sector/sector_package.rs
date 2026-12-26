use crate::data::sector::sector_description::SectorDescription;

/// Packed sector: its description and its buffer.
#[derive(Debug)]
pub struct SectorPackage {
  pub description: SectorDescription,
  pub buffer: Vec<u8>,
}
