use xrf_editor_core::session::Sessions;

use crate::encoding::TextureDocument;

/// The textures each tool has open, each closed with the tool or when the tool lets it go.
pub type TextureDocuments = Sessions<TextureDocument>;
