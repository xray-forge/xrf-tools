use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_math::Rect;
use xrf_xml::XmlElement;

use crate::description::{
  XML_ATTRIBUTE_HEIGHT, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_WIDTH, XML_ATTRIBUTE_X, XML_ATTRIBUTE_Y,
};

/// Sprite a texture description declares.
pub(crate) struct TextureSpriteDescriptor {
  pub(crate) id: String,
  pub(crate) rect: Rect<u32>,
}

impl TextureSpriteDescriptor {
  /// Reads the sprite of a `<texture>` node, or returns `None` when an attribute is missing or unusable.
  pub(crate) fn new_optional_from_node(node: &XmlElement) -> Option<Self> {
    let id: &str = node.find_attribute(XML_ATTRIBUTE_ID)?;
    let rect: Rect<u32> = Rect {
      x: Self::read_pixels(node, XML_ATTRIBUTE_X)?,
      y: Self::read_pixels(node, XML_ATTRIBUTE_Y)?,
      width: Self::read_pixels(node, XML_ATTRIBUTE_WIDTH)?,
      height: Self::read_pixels(node, XML_ATTRIBUTE_HEIGHT)?,
    };

    (rect.width > 0 && rect.height > 0).then(|| Self {
      id: String::from(id),
      rect,
    })
  }

  /// Reads a whole number of pixels, or returns `None`; padding is allowed, as shipped files have it.
  fn read_pixels(node: &XmlElement, name: &str) -> Option<u32> {
    node.find_attribute(name)?.trim().parse::<u32>().ok()
  }

  /// Returns the name of the sprite's own file, its id as spelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the id is not one host file name.
  pub(crate) fn to_host_file_name(&self, extension: XrayExtension) -> XrfResult<HostFileName> {
    Ok(HostFileName::new(&self.id, "Sprite id")?.with_extension(extension.as_str()))
  }
}
