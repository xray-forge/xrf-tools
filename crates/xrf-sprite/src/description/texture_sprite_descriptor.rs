use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_xml::XmlElement;

use crate::description::{
  XML_ATTRIBUTE_HEIGHT, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_WIDTH, XML_ATTRIBUTE_X, XML_ATTRIBUTE_Y,
};
use crate::sheet::SpriteRect;

/// Description of single texture sprite.
pub struct TextureSpriteDescriptor {
  pub id: String,
  pub x: u32,
  pub y: u32,
  pub w: u32,
  pub h: u32,
}

impl TextureSpriteDescriptor {
  pub fn new<T>(id: T, x: u32, y: u32, w: u32, h: u32) -> Self
  where
    T: Into<String>,
  {
    assert!(w > 0, "Expected valid sprite width, got {w} instead");
    assert!(h > 0, "Expected valid sprite height, {h} instead");

    Self {
      id: id.into(),
      x,
      y,
      w,
      h,
    }
  }

  /// The sprite a `<texture>` node declares, or `None` when the node lacks an attribute or spells one a sprite cannot
  /// have.
  pub fn new_optional_from_node(node: &XmlElement) -> Option<Self> {
    let id: &str = node.find_attribute(XML_ATTRIBUTE_ID)?;
    let x: u32 = Self::read_pixels(node, XML_ATTRIBUTE_X)?;
    let y: u32 = Self::read_pixels(node, XML_ATTRIBUTE_Y)?;
    let w: u32 = Self::read_pixels(node, XML_ATTRIBUTE_WIDTH)?;
    let h: u32 = Self::read_pixels(node, XML_ATTRIBUTE_HEIGHT)?;

    (w > 0 && h > 0).then(|| Self::new(id, x, y, w, h))
  }

  /// A number of pixels, or `None` when the attribute is absent or is not a whole one; shipped files pad some.
  fn read_pixels(node: &XmlElement, name: &str) -> Option<u32> {
    node.find_attribute(name)?.trim().parse::<u32>().ok()
  }

  /// Where the sprite sits on its sheet.
  pub(crate) fn get_rect(&self) -> SpriteRect {
    SpriteRect {
      x: self.x,
      y: self.y,
      w: self.w,
      h: self.h,
    }
  }

  /// The file this sprite is stored as on its own, named for its id as spelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the id is not one host file name.
  pub fn to_host_file_name(&self, extension: XrayExtension) -> XrfResult<HostFileName> {
    Ok(HostFileName::new(&self.id, "Sprite id")?.with_extension(extension.as_str()))
  }
}
