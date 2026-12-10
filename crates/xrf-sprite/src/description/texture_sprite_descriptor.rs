use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::HostFileName;
use xrf_xml::XmlElement;

use crate::description::{
  XML_ATTRIBUTE_HEIGHT, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_WIDTH, XML_ATTRIBUTE_X, XML_ATTRIBUTE_Y,
};
use crate::sheet::SpriteRect;

/// One sprite a texture description declares.
pub(crate) struct TextureSpriteDescriptor {
  pub(crate) id: String,
  pub(crate) rect: SpriteRect,
}

impl TextureSpriteDescriptor {
  /// The sprite a `<texture>` node declares, or `None` when the node lacks an attribute or spells one a sprite cannot
  /// have.
  pub(crate) fn new_optional_from_node(node: &XmlElement) -> Option<Self> {
    let id: &str = node.find_attribute(XML_ATTRIBUTE_ID)?;
    let rect: SpriteRect = SpriteRect {
      x: Self::read_pixels(node, XML_ATTRIBUTE_X)?,
      y: Self::read_pixels(node, XML_ATTRIBUTE_Y)?,
      w: Self::read_pixels(node, XML_ATTRIBUTE_WIDTH)?,
      h: Self::read_pixels(node, XML_ATTRIBUTE_HEIGHT)?,
    };

    (rect.w > 0 && rect.h > 0).then(|| Self {
      id: String::from(id),
      rect,
    })
  }

  /// A number of pixels, or `None` when the attribute is absent or is not a whole one; shipped files pad some.
  fn read_pixels(node: &XmlElement, name: &str) -> Option<u32> {
    node.find_attribute(name)?.trim().parse::<u32>().ok()
  }

  /// The file this sprite is stored as on its own, named for its id as spelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the id is not one host file name.
  pub(crate) fn to_host_file_name(&self, extension: XrayExtension) -> XrfResult<HostFileName> {
    Ok(HostFileName::new(&self.id, "Sprite id")?.with_extension(extension.as_str()))
  }
}
