use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_item::AlifeObjectItem;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;

/// A document, `CSE_ALifeItemDocument`: an item whose spawn packet ends with an info portion.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectItemDocument {
  pub base: AlifeObjectItem,
  /// Info portion given on reading, `m_wDoc`.
  pub info_portion: String,
}

impl AlifePacketsReadWrite for AlifeObjectItemDocument {
  fn set_spawned_update(&mut self, header: &SpawnPacketHeader) {
    self.base.set_spawned_update(header);
  }

  /// Reads a document from both packets.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectItem::read(spawn, update, layout)?,
      info_portion: spawn.read_w1251_string()?,
    })
  }

  /// Writes a document into both packets.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_w1251_string(&self.info_portion)?;

    Ok(())
  }

  /// Imports a document from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectItem::import(section_name, ltx, layout)?,
      info_portion: section.read_field("item_document.info_portion")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("item_document.info_portion", &self.info_portion);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_ltx::Ltx;
  use xrf_math::Vector3d;

  use crate::data::alife::inherited::alife_object_item::AlifeObjectItem;
  use crate::data::alife::inherited::alife_object_item_document::AlifeObjectItemDocument;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;

  fn new_object() -> AlifeObjectItemDocument {
    AlifeObjectItemDocument {
      base: AlifeObjectItem::new_mock(Vector3d::new(5.0, -1.5, 12.25)),
      info_portion: String::from("zat_b12_documents_read"),
    }
  }

  // The info portion ends the spawn packet; the update packet is the item's.
  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectItemDocument = new_object();

    assert_eq!(
      original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?,
      (52 + original.info_portion.len() + 1, 54, original)
    );

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: AlifeObjectItemDocument = new_object();
    let mut ltx: Ltx = Ltx::new();

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(
      AlifeObjectItemDocument::import("data", &ltx, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectItemDocument = new_object();

    assert_eq!(
      serde_json::from_str::<AlifeObjectItemDocument>(&serde_json::to_string(&original).map_serialization_err()?)
        .map_serialization_err()?,
      original
    );

    Ok(())
  }
}
