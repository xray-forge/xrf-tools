use std::path::Path;

use crate::project::describe::translation_finding::TranslationFinding;

/// Event of a build, format, initialize, parse or verify run, sent to its listener as it happens.
///
/// It borrows from the run, so a listener that keeps one must copy what it needs.
#[derive(Clone, Copy, Debug)]
pub enum TranslationEvent<'e> {
  /// A path passed over because it is not a source the run reads.
  FileSkipped { path: &'e Path },
  /// A build found its sources and is about to compile them.
  BuildStarted { sources: usize },
  /// A build is compiling one source, named as messages name it.
  SourceBuilding { subject: &'e str },
  /// A build is writing one string table.
  TableWriting { path: &'e Path },
  /// A format run or check selected its sources.
  FormatStarted { files: usize, is_check: bool },
  /// A format run or check finished one source: already canonical, reported by a check, or rewritten.
  SourceFormatted {
    path: &'e Path,
    is_changed: bool,
    is_check: bool,
  },
  /// An initialization is walking a directory.
  InitializeStarted { directory: &'e Path },
  /// An initialization gave an id an explicit empty entry for a language.
  KeyInitialized { id: &'e str, language: &'e str },
  /// An import resolved the scope it reads from.
  ParseStarted {
    scope: &'e str,
    language: &'e str,
    is_dry_run: bool,
  },
  /// An import left a source as it was, because merging changed nothing.
  SourceUnchanged { path: &'e Path },
  /// An import created or updated a source, or would have in a dry run.
  SourceWritten {
    path: &'e Path,
    is_new: bool,
    is_dry_run: bool,
  },
  /// A verification found its sources and is about to check them.
  VerifyStarted { sources: usize },
  /// A verification found an id with no text in a language.
  KeyMissing {
    key: &'e str,
    language: &'e str,
    subject: &'e str,
  },
  /// A verification found text in one source that the game would refuse or show wrong.
  FindingFound {
    subject: &'e str,
    finding: &'e TranslationFinding,
  },
}
