use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_item::AlifeObjectItem;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;

/// An outfit, `CSE_ALifeItemCustomOutfit`. The update packet repeats the condition after the item's fields.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectItemCustomOutfit {
  pub base: AlifeObjectItem,
  /// Quantised condition of the update packet, which the engine reads over the spawn packet's.
  pub update_condition: u8,
}

impl AlifeObjectItemCustomOutfit {
  /// Returns the condition the engine reads from the update packet.
  pub fn get_update_condition(&self) -> f32 {
    AlifeObjectItem::dequantize_condition(self.update_condition)
  }
}

impl AlifePacketsReadWrite for AlifeObjectItemCustomOutfit {
  /// Sets the item's fields and the quantised condition of the spawn packet.
  fn set_spawned_update(&mut self, header: &SpawnPacketHeader) {
    self.base.set_spawned_update(header);
    self.update_condition = AlifeObjectItem::quantize_condition(self.base.condition);
  }

  /// Reads an outfit from both packets.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectItem::read(spawn, update, layout)?,
      update_condition: update.read_u8()?,
    })
  }

  /// Writes an outfit into both packets.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    update.write_u8(self.update_condition)?;

    Ok(())
  }

  /// Imports an outfit from its LTX section.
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
      update_condition: section.read_field("item_custom_outfit.update_condition")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("item_custom_outfit.update_condition", self.update_condition);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_ltx::Ltx;
  use xrf_math::Vector3d;

  use crate::data::alife::inherited::alife_object_item::AlifeObjectItem;
  use crate::data::alife::inherited::alife_object_item_custom_outfit::AlifeObjectItemCustomOutfit;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;

  fn new_object() -> AlifeObjectItemCustomOutfit {
    AlifeObjectItemCustomOutfit {
      base: AlifeObjectItem::new_mock(Vector3d::new(5.0, -1.5, 12.25)),
      update_condition: 255,
    }
  }

  // The quantised condition is one byte after the item's physics state.
  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectItemCustomOutfit = new_object();

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (52, 55, original));

    Ok(())
  }

  // Without a physics state: the item's zero byte, then the condition.
  #[test]
  fn reads_the_condition_after_an_absent_physics_state() -> XrfResult {
    let mut original: AlifeObjectItemCustomOutfit = new_object();

    original.base.update_state = None;
    original.update_condition = 128;

    assert_eq!(
      original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?,
      (52, 2, original.clone())
    );
    assert!((original.get_update_condition() - 0.502).abs() < 1e-3);

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: AlifeObjectItemCustomOutfit = new_object();
    let mut ltx: Ltx = Ltx::new();

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(
      AlifeObjectItemCustomOutfit::import("data", &ltx, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectItemCustomOutfit = new_object();

    assert_eq!(
      serde_json::from_str::<AlifeObjectItemCustomOutfit>(&serde_json::to_string(&original).map_serialization_err()?)
        .map_serialization_err()?,
      original
    );

    Ok(())
  }
}
