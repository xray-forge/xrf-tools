use xrf_dds::D3DFormat;
use xrf_dds::fixtures::DdsFileFixture;
use xrf_error::XrfResult;
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::{RenderAssetSource, RenderLevelSource, RenderTextureQuality};

/// Source of an empty level without textures: every request still takes a slot, which loads as missing.
pub(crate) struct EmptySource;

impl RenderAssetSource for EmptySource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(None)
  }
}

impl RenderLevelSource for EmptySource {
  fn get_sector_count(&self) -> u32 {
    0
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

/// Bytes of the texture `DetailedSource` reads: three levels of DXT1, eight bytes a block.
pub(crate) const DETAILED_BYTES: u64 = 86_016 * 8;

/// Source whose every texture is 1024 texels a side with three mips.
pub(crate) struct DetailedSource {
  pub quality: Option<RenderTextureQuality>,
}

impl RenderAssetSource for DetailedSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn get_texture_quality(&self) -> Option<RenderTextureQuality> {
    self.quality
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    // 65,536 blocks at the top level, then 16,384 and 4,096.
    Ok(Some(
      DdsFileFixture::new(D3DFormat::DXT1, 1024, 1024)
        .with_levels(3)
        .to_bytes(vec![0; DETAILED_BYTES as usize]),
    ))
  }
}
