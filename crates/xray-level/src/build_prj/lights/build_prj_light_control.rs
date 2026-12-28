use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;

use crate::build_prj::build_prj_name::BuildPrjName;

/// One light layer, `b_light_control` (`communicate.h`), which a static light names by index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildPrjLightControl {
  /// Layer name; xrLC looks for `$hemi`, `$sun` and `$static`.
  pub name: BuildPrjName,
  /// One word per frame at 30 frames a second, by the format's own comment; `SceneBuilder::BuildLightControl` never
  /// fills it.
  pub data: Vec<u32>,
}

impl BuildPrjLightControl {
  /// Bytes a layer occupies before its data: the name and the data count.
  #[cfg(test)]
  pub(crate) const HEAD_SIZE: u64 = BuildPrjName::SHORT_SIZE as u64 + 4;
}

impl ChunkReadWrite for BuildPrjLightControl {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let name: BuildPrjName = BuildPrjName::read(reader, BuildPrjName::SHORT_SIZE)?;
    let count: u32 = reader.read_u32()?;
    let data: Vec<u32> = reader.read_records(count.into(), "build project light control data")?;

    Ok(Self { name, data })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    self.name.write(writer, BuildPrjName::SHORT_SIZE)?;

    writer.write_u32(u32::narrow(self.data.len(), "build project light control data")?)?;
    writer.write_records(&self.data)
  }
}
