use xrf_editor_core::session::Sessions;

use crate::encoding::TextureDocument;

/// Open texture documents of every tool, closed with the tool or on its request.
pub type TextureDocuments = Sessions<TextureDocument>;
