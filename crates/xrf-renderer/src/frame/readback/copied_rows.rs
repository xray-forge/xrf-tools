use crate::frame::readback::gpu_readback::GpuReadback;
use crate::frame::readback::pool::readback_pool::ReadbackPool;

/// A texture of four bytes a texel as a copy lays it in a buffer: its rows top to bottom, each padded to what copies
/// align to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CopiedRows {
  width: u32,
  height: u32,
}

impl CopiedRows {
  /// Bytes a texel takes.
  const TEXEL: u32 = 4;

  pub(crate) fn new((width, height): (u32, u32)) -> Self {
    Self { width, height }
  }

  /// Texels across and down.
  pub(crate) fn get_size(self) -> (u32, u32) {
    (self.width, self.height)
  }

  /// Bytes a row of the copy takes, its padding in it.
  pub(crate) fn get_stride(self) -> u32 {
    (self.width * Self::TEXEL).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
  }

  /// A buffer the copy fits whole, leased from `pool`.
  pub(crate) fn lease_readback(self, pool: &ReadbackPool) -> GpuReadback {
    pool.lease(u64::from(self.get_stride()) * u64::from(self.height))
  }

  /// Copies the rows standing at `source` into `readback`, asked for once the copy is submitted.
  pub(crate) fn record(
    self,
    encoder: &mut wgpu::CommandEncoder,
    source: wgpu::TexelCopyTextureInfo<'_>,
    readback: &GpuReadback,
  ) {
    encoder.copy_texture_to_buffer(
      source,
      wgpu::TexelCopyBufferInfo {
        buffer: readback.get_buffer(),
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(self.get_stride()),
          rows_per_image: Some(self.height),
        },
      },
      wgpu::Extent3d {
        width: self.width,
        height: self.height,
        depth_or_array_layers: 1,
      },
    );
    readback.mark_recorded();
  }

  /// The copied texels as they are, without the padding: one copy where the rows carry none, as a width of a multiple
  /// of 64 texels does.
  pub(crate) fn read(self, copied: &[u8]) -> Vec<u8> {
    if self.get_stride() == self.width * Self::TEXEL
      && let Some(texels) = copied.get(..self.get_tight_size())
    {
      return texels.to_vec();
    }

    let mut texels: Vec<u8> = Vec::with_capacity(self.get_tight_size());

    for row in self.list_rows(copied) {
      texels.extend_from_slice(row);
    }

    texels
  }

  /// Each copied texel's last byte, its alpha.
  pub(crate) fn read_alpha(self, copied: &[u8]) -> Vec<u8> {
    self
      .list_rows(copied)
      .flat_map(|row| row.as_chunks::<4>().0)
      .map(|texel| texel[3])
      .collect()
  }

  /// The copied picture of `format` as RGBA texels, opaque; a format other than BGRA is taken for RGBA.
  pub(crate) fn read_opaque(self, copied: &[u8], format: wgpu::TextureFormat) -> Vec<u8> {
    let mut pixels: Vec<u8> = vec![0; self.get_tight_size()];

    // The format is asked once rather than a texel, so each loop over the texels is vectorised.
    match format {
      wgpu::TextureFormat::Bgra8Unorm => {
        self.rewrite(&mut pixels, copied, |_, [blue, green, red, _]| [red, green, blue, 255]);
      }
      _ => self.rewrite(&mut pixels, copied, |_, [red, green, blue, _]| [red, green, blue, 255]),
    }

    pixels
  }

  /// Writes the copied reversed depth into the alpha of `pixels`, RGBA texels of the same size: opaque where anything
  /// was drawn, clear where the depth stayed at the far plane's zero.
  pub(crate) fn write_coverage(self, copied: &[u8], pixels: &mut [u8]) {
    self.rewrite(pixels, copied, |[red, green, blue, _], depth| {
      [red, green, blue, if f32::from_le_bytes(depth) > 0.0 { 255 } else { 0 }]
    });
  }

  /// Makes every texel of `pixels` what `convert` answers for it and the copied texel at its place.
  fn rewrite(self, pixels: &mut [u8], copied: &[u8], convert: impl Fn([u8; 4], [u8; 4]) -> [u8; 4]) {
    for (pixels, copied) in pixels
      .chunks_exact_mut((self.width * Self::TEXEL) as usize)
      .zip(self.list_rows(copied))
    {
      for (pixel, copied) in pixels.as_chunks_mut().0.iter_mut().zip(copied.as_chunks().0) {
        *pixel = convert(*pixel, *copied);
      }
    }
  }

  /// The copied rows, each without its padding.
  fn list_rows(self, copied: &[u8]) -> impl Iterator<Item = &[u8]> {
    copied
      .chunks_exact(self.get_stride() as usize)
      .take(self.height as usize)
      .map(move |row| &row[..(self.width * Self::TEXEL) as usize])
  }

  /// Bytes its texels take without the padding.
  fn get_tight_size(self) -> usize {
    self.width as usize * self.height as usize * Self::TEXEL as usize
  }
}
