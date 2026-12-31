use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostRelativePath;
use xrf_math::Rect;
use xrf_vfs::XrayLogicalPath;

use crate::description::TextureSpriteDescriptor;

/// Sheet a texture description declares, with its sprites.
pub(crate) struct TextureFileDescriptor {
  /// X-Ray name of the sheet, as first spelled.
  pub(crate) name: String,
  pub(crate) sprites: Vec<TextureSpriteDescriptor>,
}

impl TextureFileDescriptor {
  pub(crate) fn new(name: &str) -> Self {
    Self {
      name: String::from(name),
      sprites: Vec::new(),
    }
  }

  /// Converts the sheet's X-Ray name into a path below a host root.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet name is not a logical path, or is no host path below the root.
  pub(crate) fn to_host_relative_path(&self) -> XrfResult<HostRelativePath> {
    HostRelativePath::new(XrayLogicalPath::new(&self.name)?.as_str(), "Texture sheet name")
  }

  /// Returns the path of the sheet's DDS below a host root.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::to_host_relative_path`] does.
  pub(crate) fn to_sheet_path(&self) -> XrfResult<HostRelativePath> {
    Ok(
      self
        .to_host_relative_path()?
        .with_extension(XrayExtension::Dds.as_str()),
    )
  }

  /// Returns the path of each sprite's own DDS below a host root, inside the sheet's directory, in sprite order.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet name is no host path below the root, or a sprite id is not one host file name.
  pub(crate) fn to_sprite_paths(&self) -> XrfResult<Vec<HostRelativePath>> {
    let sheet: HostRelativePath = self.to_host_relative_path()?;

    self
      .sprites
      .iter()
      .map(|sprite| Ok(sheet.join(&sprite.to_host_file_name(XrayExtension::Dds)?)))
      .collect()
  }

  /// Returns each sprite's rectangle on the sheet, in sprite order.
  pub(crate) fn list_rects(&self) -> impl Iterator<Item = Rect<u32>> {
    self.sprites.iter().map(|sprite| sprite.rect)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_math::Rect;

  use crate::description::{TextureFileDescriptor, TextureSpriteDescriptor};

  fn sprite_of(id: &str) -> TextureSpriteDescriptor {
    TextureSpriteDescriptor {
      id: String::from(id),
      rect: Rect::new(0, 0, 4, 4),
    }
  }

  #[test]
  fn converts_a_nested_sheet_name_to_a_host_path() {
    let descriptor: TextureFileDescriptor = TextureFileDescriptor::new(r"ui\ui_actor_weapons");

    assert_eq!(
      descriptor
        .to_host_relative_path()
        .expect("valid logical path")
        .as_path(),
      PathBuf::from("ui").join("ui_actor_weapons")
    );
  }

  #[test]
  fn places_each_sprite_inside_its_sheet_directory_as_spelled() {
    let mut descriptor: TextureFileDescriptor = TextureFileDescriptor::new(r"ui\ui_icons");

    descriptor.sprites.push(sprite_of("ui_icon_PDA"));

    assert_eq!(
      descriptor
        .to_sprite_paths()
        .expect("valid sprite ids")
        .iter()
        .map(|path| path.as_path().to_path_buf())
        .collect::<Vec<PathBuf>>(),
      [PathBuf::from("ui").join("ui_icons").join("ui_icon_PDA.dds")]
    );
  }

  #[test]
  fn refuses_a_sheet_name_with_a_drive() {
    for name in [r"c:\victim", "c:victim", r"ui\sheet:stream"] {
      assert!(
        TextureFileDescriptor::new(name).to_host_relative_path().is_err(),
        "'{name}' must not become a host path"
      );
    }
  }

  #[test]
  fn refuses_a_sprite_id_that_leaves_its_sheet_directory() {
    for id in [
      r"..\..\victim",
      "../../victim",
      r"nested\victim",
      "/rooted",
      r"c:\victim",
      "c:victim",
      "",
      "..",
    ] {
      let mut descriptor: TextureFileDescriptor = TextureFileDescriptor::new(r"ui\ui_icons");

      descriptor.sprites.push(sprite_of(id));

      assert!(
        descriptor.to_sprite_paths().is_err(),
        "sprite id '{id}' must be refused"
      );
    }
  }
}
