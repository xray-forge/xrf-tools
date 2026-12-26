use xrf_editor_core::session::Sessions;
use xrf_translation::TranslationProjectDescriptor;

/// Open translation projects, each held by the tool that opened it and read again when a commit changes a file it read.
pub type TranslationProjects = Sessions<TranslationProjectDescriptor>;
