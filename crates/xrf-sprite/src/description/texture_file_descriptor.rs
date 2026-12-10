use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostRelativePath;
use xrf_vfs::XrayLogicalPath;

use crate::description::TextureSpriteDescriptor;
use crate::sheet::SpriteRect;

/// One sheet a texture description declares, and the sprites on it.
pub(crate) struct TextureFileDescriptor {
  /// The sheet's X-Ray name, as spelled where it is first met.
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

  /// Converts this description's X-Ray sheet name into a path below a host root.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet name is not a logical path, or is no host path below the root.
  pub(crate) fn to_host_relative_path(&self) -> XrfResult<HostRelativePath> {
    HostRelativePath::new(XrayLogicalPath::new(&self.name)?.as_str(), "Texture sheet name")
  }

  /// Where each sprite's own DDS sits below a host root, in sprite order: inside the sheet's directory.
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

  /// Where each sprite sits on the sheet, in sprite order.
  pub(crate) fn list_rects(&self) -> impl Iterator<Item = SpriteRect> {
    self.sprites.iter().map(|sprite| sprite.rect)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use crate::description::{TextureFileDescriptor, TextureSpriteDescriptor};
  use crate::sheet::SpriteRect;

  fn sprite_of(id: &str) -> TextureSpriteDescriptor {
    TextureSpriteDescriptor {
      id: String::from(id),
      rect: SpriteRect { x: 0, y: 0, w: 4, h: 4 },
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
