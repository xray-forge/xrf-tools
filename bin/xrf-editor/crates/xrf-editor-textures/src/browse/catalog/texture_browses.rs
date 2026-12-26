use xrf_editor_core::session::Sessions;

use crate::browse::TextureCatalog;

/// Open browses of every tool, each restored whole after a page reload.
pub type TextureBrowses = Sessions<TextureCatalog>;
