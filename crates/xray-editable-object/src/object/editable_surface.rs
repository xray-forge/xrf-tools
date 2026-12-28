use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// Surface of an editable object, `CSurface` in `EOBJ_CHUNK_SURFACES3`: a named material for a mesh's faces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableSurface {
  /// Name the meshes' face lists refer to.
  pub name: String,
  /// Engine shader the game draws with, such as `def_shaders\def_vertex`.
  pub shader: String,
  /// Compiler shader xrLC lights level geometry with.
  pub compiler_shader: String,
  /// Game material for sound, marks and physics.
  pub game_material: String,
  pub texture: String,
  /// Name of the UV map the texture uses.
  pub vmap: String,
  /// `CSurface::m_Flags`: bit 0 is two-sided.
  pub flags: u32,
  /// Vertex format as `D3DFVF_*` bits.
  pub fvf: u32,
  /// Number of texture coordinate sets; the SDK writes 1 and refuses less.
  pub texture_coordinate_count: u32,
}

impl EditableSurface {
  /// Size of a surface with six empty strings, and its three numbers.
  pub const MIN_SERIALIZED_SIZE: u64 = 6 + 3 * 4;

  /// `CSurface::sf2Sided`.
  pub const TWO_SIDED_FLAG: u32 = 1;

  /// `D3DFVF_XYZ | D3DFVF_NORMAL | D3DFVF_TEX1`, the vertex format the Actor Editor gives a model's surfaces.
  pub const POSITION_NORMAL_UV_FVF: u32 = 0x112;

  /// Name of a surface's UV map, matched to the mesh's `texture` map ignoring case.
  pub const UV_MAP_NAME: &'static str = "Texture";

  /// `D3DFVF_TEXCOUNT_MASK` and `D3DFVF_TEXCOUNT_SHIFT`.
  const FVF_TEXTURE_COUNT_MASK: u32 = 0xF00;
  const FVF_TEXTURE_COUNT_SHIFT: u32 = 8;

  /// Returns whether both sides are drawn.
  pub const fn is_two_sided(&self) -> bool {
    self.flags & Self::TWO_SIDED_FLAG != 0
  }

  /// Returns the number of texture coordinate sets in the vertex format; both OGF exports require one.
  pub const fn get_fvf_texture_sets(&self) -> u32 {
    (self.fvf & Self::FVF_TEXTURE_COUNT_MASK) >> Self::FVF_TEXTURE_COUNT_SHIFT
  }
}

impl ChunkReadWrite for EditableSurface {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      name: reader.read_w1251_string()?,
      shader: reader.read_w1251_string()?,
      compiler_shader: reader.read_w1251_string()?,
      game_material: reader.read_w1251_string()?,
      texture: reader.read_w1251_string()?,
      vmap: reader.read_w1251_string()?,
      flags: reader.read_u32()?,
      fvf: reader.read_u32()?,
      texture_coordinate_count: reader.read_u32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.name)?;
    writer.write_w1251_string(&self.shader)?;
    writer.write_w1251_string(&self.compiler_shader)?;
    writer.write_w1251_string(&self.game_material)?;
    writer.write_w1251_string(&self.texture)?;
    writer.write_w1251_string(&self.vmap)?;
    writer.write_u32(self.flags)?;
    writer.write_u32(self.fvf)?;
    writer.write_u32(self.texture_coordinate_count)?;

    Ok(())
  }
}
