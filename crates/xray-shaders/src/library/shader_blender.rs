use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

use crate::library::{ShaderBlenderClass, ShaderBlenderProperty, ShaderFixedString};

/// Compiled blender of `shaders.xr`, which a shader name resolves to.
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderBlender {
  pub class: ShaderBlenderClass,
  /// Shader name used by meshes, level surfaces and configs, such as `models\model_aref`.
  pub name: String,
  /// Name of the machine the SDK last saved it on.
  pub computer: String,
  /// Save time as the SDK stores it, `CBlender_DESC::cTime`.
  pub time: u32,
  /// Format version of the class, which decides the order its `Load` reads properties in.
  pub version: u16,
  pub properties: Vec<ShaderBlenderProperty>,
}

impl ShaderBlender {
  /// Size in bytes of `CBlender_DESC::cName` (`Layers/xrRender/Blender.h`).
  pub const NAME_SIZE: usize = 128;
  /// Size in bytes of `CBlender_DESC::cComputer`.
  pub const COMPUTER_SIZE: usize = 32;

  /// Size in bytes of `CBlender_DESC`, which the engine reads whole before the properties
  /// (`Layers/xrRender/ResourceManager_Loader.cpp`).
  pub const DESCRIPTION_SIZE: usize = ShaderBlenderClass::TAG_SIZE
    + Self::NAME_SIZE
    + Self::COMPUTER_SIZE
    + size_of::<u32>()
    + size_of::<u16>()
    + Self::DESCRIPTION_PADDING_SIZE;

  /// `IBlender::oPriority`, written for every class by the base `Save` (`Layers/xrRender/Blender.cpp`).
  pub const PRIORITY_PROPERTY: &'static str = "Priority";
  /// `IBlender::oStrictSorting`, written for every class by the base `Save`.
  pub const STRICT_SORTING_PROPERTY: &'static str = "Strict sorting";
  /// Group of the base texture, which `IBlender::Save` writes for every class.
  pub const BASE_TEXTURE_MARKER: &'static str = "Base Texture";
  /// Property holding the texture's name in every texture group.
  pub const TEXTURE_NAME_PROPERTY: &'static str = "Name";
  /// Name of a texture slot with nothing bound to it (`Layers/xrRender/Blender_Recorder.cpp`).
  pub const NULL_TEXTURE: &'static str = "$null";

  /// Prefix of a base slot's name, followed by the slot's index.
  const BASE_SLOT_PREFIX: &'static str = "$base";

  /// Padding that `#pragma pack(push, 4)` leaves after the two-byte version.
  const DESCRIPTION_PADDING_SIZE: usize = 2;

  /// Finds a property by name, or returns `None` when the class does not write it.
  pub fn find_property(&self, name: &str) -> Option<&ShaderBlenderProperty> {
    self.properties.iter().find(|property| property.name == name)
  }

  /// Iterates over the properties between `marker` and the next marker.
  pub fn group<'a>(&'a self, marker: &'a str) -> impl Iterator<Item = &'a ShaderBlenderProperty> {
    self
      .properties
      .iter()
      .skip_while(move |property| !(property.is_marker() && property.name == marker))
      .skip(1)
      .take_while(|property| !property.is_marker())
  }

  /// Returns the texture named by the property `name` in the group `marker`.
  pub fn texture<'a>(&'a self, marker: &'a str, name: &str) -> Option<&'a str> {
    self
      .group(marker)
      .find(|property| property.name == name)
      .and_then(ShaderBlenderProperty::texture)
  }

  /// Returns the value of the integer property `name`, or `None` when it is missing or of another type.
  pub fn integer(&self, name: &str) -> Option<i32> {
    self.find_property(name).and_then(ShaderBlenderProperty::integer)
  }

  /// Returns the selected item of the token property `name`, or `None` when it is missing or of another type.
  pub fn token(&self, name: &str) -> Option<u32> {
    self.find_property(name).and_then(ShaderBlenderProperty::token)
  }

  /// Returns the value of the boolean property `name`, or `None` when it is missing or of another type.
  pub fn boolean(&self, name: &str) -> Option<bool> {
    self.find_property(name).and_then(ShaderBlenderProperty::boolean)
  }

  /// Returns whether surfaces are drawn in the sorted pass, `false` when the property is missing.
  pub fn is_strict_sorting(&self) -> bool {
    self.boolean(Self::STRICT_SORTING_PROPERTY).unwrap_or(false)
  }

  /// Returns the texture of the base slot for a surface with the texture list `textures`.
  ///
  /// `$base0` to `$base7` index the list, `$null` or an empty name is no texture, and any other name is the texture
  /// itself.
  pub fn base_texture<'a>(&'a self, textures: &'a [String]) -> Option<&'a str> {
    let declared: &str = self.texture(Self::BASE_TEXTURE_MARKER, Self::TEXTURE_NAME_PROPERTY)?;

    match Self::parse_base_slot(declared) {
      Some(slot) => textures.get(slot).map(String::as_str),
      None => Some(declared).filter(|name| !name.is_empty() && *name != Self::NULL_TEXTURE),
    }
  }

  /// Returns the index of a `$base<N>` slot name, or `None` for a texture's own name.
  ///
  /// `ParseName` compares with exactly `$base0` to `$base7` (`Layers/xrRender/Blender_Recorder.cpp`), so `$base8`,
  /// `$base01` or `$base+1` names a texture.
  fn parse_base_slot(declared: &str) -> Option<usize> {
    match declared.strip_prefix(Self::BASE_SLOT_PREFIX)?.as_bytes() {
      [digit @ b'0'..=b'7'] => Some(usize::from(digit - b'0')),
      _ => None,
    }
  }
}

impl ChunkReadWrite for ShaderBlender {
  /// Reads one blender chunk: its description, then properties up to the chunk's end.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let class: ShaderBlenderClass = ShaderBlenderClass::from_raw(reader.read_u64()?);
    let name: String = ShaderFixedString::read(reader, Self::NAME_SIZE, "blender name")?;
    let computer: String = ShaderFixedString::read(reader, Self::COMPUTER_SIZE, "blender computer name")?;
    let time: u32 = reader.read_u32()?;
    let version: u16 = reader.read_u16()?;

    // Padding of the engine's description struct after the version.
    reader.read_u16()?;

    // Not reserved: the format stores no property count, and the most the chunk could hold is far too many.
    let mut properties: Vec<ShaderBlenderProperty> = Vec::new();

    while reader.has_data() {
      properties.push(reader.read_xr::<ShaderBlenderProperty>()?);
    }

    Ok(Self {
      class,
      name,
      computer,
      time,
      version,
      properties,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u64(self.class.raw())?;
    ShaderFixedString::write(writer, &self.name, Self::NAME_SIZE, "blender name")?;
    ShaderFixedString::write(writer, &self.computer, Self::COMPUTER_SIZE, "blender computer name")?;
    writer.write_u32(self.time)?;
    writer.write_u16(self.version)?;
    writer.write_u16(0)?;

    for property in &self.properties {
      property.write(writer)?;
    }

    Ok(())
  }
}
