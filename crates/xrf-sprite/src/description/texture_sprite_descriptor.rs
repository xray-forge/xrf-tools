use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_xml::XmlElement;

use crate::description::{
  XML_ATTRIBUTE_HEIGHT, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_WIDTH, XML_ATTRIBUTE_X, XML_ATTRIBUTE_Y,
};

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

  pub fn new_optional_from_node(node: &XmlElement) -> Option<Self> {
    let id: Option<&str> = node.find_attribute(XML_ATTRIBUTE_ID);
    let x: Option<&str> = node.find_attribute(XML_ATTRIBUTE_X);
    let y: Option<&str> = node.find_attribute(XML_ATTRIBUTE_Y);
    let w: Option<&str> = node.find_attribute(XML_ATTRIBUTE_WIDTH);
    let h: Option<&str> = node.find_attribute(XML_ATTRIBUTE_HEIGHT);

    if id.is_none() || x.is_none() || y.is_none() || w.is_none() || h.is_none() {
      None
    } else {
      let id: &str = id?;
      let x: u32 = x?.trim().parse::<u32>().unwrap_or(0);
      let y: u32 = y?.trim().parse::<u32>().unwrap_or(0);
      let w: u32 = w?.trim().parse::<u32>().unwrap_or(0);
      let h: u32 = h?.trim().parse::<u32>().unwrap_or(0);

      if Self::is_valid_size(w, h) {
        Some(Self::new(id, x, y, w, h))
      } else {
        None
      }
    }
  }

  pub fn is_valid_size(w: u32, h: u32) -> bool {
    w > 0 && h > 0
  }

  /// Where the sprite ends on each axis, saturating, so a description naming a rect past `u32` is caught as out of
  /// bounds rather than wrapping back inside the sheet.
  pub fn get_dimension_boundaries(&self) -> (u32, u32) {
    (self.x.saturating_add(self.w), self.y.saturating_add(self.h))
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
