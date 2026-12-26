//! Element and attribute names of a texture description file, shared by its reader and writer.
//!
//! The engine silently ignores a tag it does not know, so the two must agree.

/// Root node of a ui texture description file, wrapping all of its `file` nodes.
pub(crate) const XML_TAG_WINDOW: &str = "w";

pub(crate) const XML_TAG_FILE: &str = "file";

pub(crate) const XML_TAG_TEXTURE: &str = "texture";

pub(crate) const XML_ATTRIBUTE_ID: &str = "id";

pub(crate) const XML_ATTRIBUTE_NAME: &str = "name";

pub(crate) const XML_ATTRIBUTE_X: &str = "x";

pub(crate) const XML_ATTRIBUTE_Y: &str = "y";

pub(crate) const XML_ATTRIBUTE_WIDTH: &str = "width";

pub(crate) const XML_ATTRIBUTE_HEIGHT: &str = "height";
