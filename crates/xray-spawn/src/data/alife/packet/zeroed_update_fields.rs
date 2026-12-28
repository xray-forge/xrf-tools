use xray_chunk::{ChunkField, ChunkFieldKind, ChunkFieldSource};
use xrf_error::XrfResult;

/// An update packet of zeros, read when an object has only a spawn packet. An optional physics state reads as none.
///
/// `AlifePacketsReadWrite::set_spawned_update` then sets what the engine derives from the spawn packet. Fields the
/// engine leaves uninitialised, such as a creature's timestamp and flags, a weapon's zoom or the machine gun's aim,
/// stay zero as the vanilla engine's xrAI writes them; GSC's build wrote heap garbage.
pub(crate) struct ZeroedUpdateFields;

impl ChunkFieldSource for ZeroedUpdateFields {
  fn read_field(&mut self, kind: ChunkFieldKind) -> XrfResult<ChunkField> {
    Ok(match kind {
      ChunkFieldKind::U8 => ChunkField::U8(0),
      ChunkFieldKind::U16 => ChunkField::U16(0),
      ChunkFieldKind::U32 => ChunkField::U32(0),
      ChunkFieldKind::U64 => ChunkField::U64(0),
      ChunkFieldKind::F32 => ChunkField::F32(0.0),
      ChunkFieldKind::Vector3 => ChunkField::Vector3([0.0; 3]),
      ChunkFieldKind::String => ChunkField::String(String::new()),
    })
  }

  fn is_ended(&self) -> bool {
    true
  }
}
