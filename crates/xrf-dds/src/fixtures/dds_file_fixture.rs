use ddsfile::{Caps2, D3DFormat, Dds, FourCC, NewD3dParams, PixelFormat, PixelFormatFlags};

/// DDS file with a legacy header over given bytes, which need not be what the header states.
#[derive(Clone, Copy, Debug)]
pub struct DdsFileFixture {
  format: D3DFormat,
  width: u32,
  height: u32,
  depth: Option<u32>,
  levels: u32,
  caps2: Option<Caps2>,
}

impl DdsFileFixture {
  /// Creates a flat picture of one level.
  pub fn new(format: D3DFormat, width: u32, height: u32) -> Self {
    Self {
      format,
      width,
      height,
      depth: None,
      levels: 1,
      caps2: None,
    }
  }

  /// Sets the number of mip levels, the base included.
  #[must_use]
  pub fn with_levels(mut self, levels: u32) -> Self {
    self.levels = levels;
    self
  }

  /// Makes it a cube of six faces.
  #[must_use]
  pub fn with_cube_faces(mut self) -> Self {
    self.caps2 = Some(Caps2::CUBEMAP | Caps2::CUBEMAP_ALLFACES);
    self
  }

  /// Makes it a volume of `depth` slices.
  #[must_use]
  pub fn with_depth(mut self, depth: u32) -> Self {
    self.depth = Some(depth);
    self.caps2 = Some(Caps2::VOLUME);
    self
  }

  /// Returns the file's bytes, with `payload` after the header as it is.
  pub fn to_bytes(self, payload: Vec<u8>) -> Vec<u8> {
    let mut dds: Dds = Dds::new_d3d(NewD3dParams {
      width: self.width,
      height: self.height,
      depth: self.depth,
      format: self.format,
      mipmap_levels: Some(self.levels),
      caps2: self.caps2,
    })
    .expect("a legacy DDS header");
    let mut bytes: Vec<u8> = Vec::new();

    // Named by its FourCC, as in real files; `ddsfile` writes this format as 64-bit RGB, which no reader accepts.
    if self.format == D3DFormat::A16B16G16R16F {
      dds.header.spf = PixelFormat {
        flags: PixelFormatFlags::FOURCC,
        fourcc: Some(FourCC(FourCC::A16B16G16R16F)),
        ..PixelFormat::default()
      };
    }

    dds.data = payload;
    dds.write(&mut bytes).expect("a written DDS");

    bytes
  }
}
