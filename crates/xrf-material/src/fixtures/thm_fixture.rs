use xray_thm::{
  ThmBumpChunk, ThmBumpMode, ThmDetailChunk, ThmFile, ThmMaterial, ThmMaterialChunk, ThmTextureFlag,
  ThmTextureParamChunk, ThmTextureType, ThmTrailingBytes,
};

/// Descriptor file under construction, starting from the one the SDK writes for a plain image.
#[derive(Clone, Debug)]
pub struct ThmFixture {
  pub file: ThmFile,
}

impl ThmFixture {
  /// Default virtual height in the SDK, `STextureParams::Clear` (`ETextureParams.h`).
  pub const DEFAULT_VIRTUAL_HEIGHT: f32 = ThmBumpChunk::DEFAULT_VIRTUAL_HEIGHT;

  /// Creates the descriptor of a plain 2D image of 512 by 512, with the SDK's defaults.
  pub fn image() -> Self {
    Self {
      file: ThmFile {
        texture_param: Some(ThmTextureParamChunk {
          width: 512,
          height: 512,
          ..ThmTextureParamChunk::default()
        }),
        ..ThmFile::new_texture()
      },
    }
  }

  pub fn with_texture_type(mut self, texture_type: ThmTextureType) -> Self {
    self.file.texture_type = Some(texture_type);
    self
  }

  pub fn without_texture_type(mut self) -> Self {
    self.file.texture_type = None;
    self
  }

  pub fn without_texture_param(mut self) -> Self {
    self.file.texture_param = None;
    self
  }

  /// Sets a bump declaration with the default virtual height.
  pub fn with_bump(mut self, mode: ThmBumpMode, name: &str) -> Self {
    self.file.bump = Some(ThmBumpChunk {
      mode,
      name: name.to_owned(),
      ..ThmBumpChunk::default()
    });
    self
  }

  pub fn with_virtual_height(mut self, virtual_height: f32) -> Self {
    if let Some(bump) = self.file.bump.as_mut() {
      bump.virtual_height = virtual_height;
    }

    self
  }

  pub fn without_bump(mut self) -> Self {
    self.file.bump = None;
    self
  }

  /// Adds bytes past the fields of a chunk, as some texture packs do in their type chunk.
  pub fn with_trailing(mut self, id: u32, data: &[u8]) -> Self {
    self.file.trailing.push(ThmTrailingBytes {
      id,
      data: data.to_vec(),
    });
    self
  }

  /// Sets the lighting model and its weight toward the second model of the pair.
  pub fn with_material(mut self, material: ThmMaterial, weight: f32) -> Self {
    self.file.material = Some(ThmMaterialChunk { material, weight });
    self
  }

  /// Sets a detail texture, and the flags that decide whether the engine applies it.
  pub fn with_detail(mut self, name: &str, scale: f32, flags: &[ThmTextureFlag]) -> Self {
    self.file.detail = Some(ThmDetailChunk {
      name: name.to_owned(),
      scale,
    });

    if let Some(param) = self.file.texture_param.as_mut() {
      for flag in flags {
        param.flags.set(*flag, true);
      }
    }

    self
  }

  /// Returns the bytes of the file, in the engine's byte order.
  ///
  /// # Panics
  ///
  /// Panics when a chunk is larger than `u32::MAX` bytes.
  pub fn to_bytes(&self) -> Vec<u8> {
    self.file.write_to_bytes().expect("fixture descriptor is writable")
  }
}
