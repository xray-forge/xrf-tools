use std::fmt::Debug;

use xrf_error::XrfResult;

use crate::dialect::{LtxLateParent, LtxResolution, LtxResolveRequest};
use crate::source::LtxDocumentSource;

/// Rules that turn a config tree into resolved sections: standard LTX here, or DLTX in `xrf-dltx`.
///
/// DLTX does not build on the standard result, because it resolves base data differently: includes rank by depth
/// instead of read order, and inheritance resolves lazily.
pub trait LtxDialect: Debug + Send + Sync {
  /// Returns the dialect's name for output and diagnostics.
  fn get_name(&self) -> &'static str;

  /// Returns whether section names are lowercased as they are read, so headers differing only in case name one section.
  ///
  /// Neither dialect folds field names or the parents named after `:`.
  fn is_folding_section_names(&self) -> bool;

  /// Returns the files that patch another config rather than standing on their own, so none is taken for an entry
  /// point.
  ///
  /// Under DLTX a `mod_system_a.ltx` beside `system.ltx` patches it. Standard LTX has no such files.
  ///
  /// # Errors
  ///
  /// Returns an error when the source cannot be listed.
  fn plan_attachments(&self, roots: &[String], source: &dyn LtxDocumentSource) -> XrfResult<Vec<String>>;

  /// Resolves one root into sections, recording what `request` asks for beside the config.
  ///
  /// A dialect that cannot answer part of the request leaves that part empty; see [`LtxResolveRequest`].
  ///
  /// # Errors
  ///
  /// Returns an error for anything the dialect refuses, which in both dialects is what the engine would refuse to start
  /// on, or for includes and parents nested past the limits that keep the stack from running out.
  fn resolve(&self, root: &str, source: &dyn LtxDocumentSource, request: LtxResolveRequest)
  -> XrfResult<LtxResolution>;

  /// Returns the parents of a root that the engine has not loaded where a section names them.
  ///
  /// [`Self::resolve`] accepts them, and only a verification pays for this walk.
  ///
  /// # Errors
  ///
  /// Returns an error when a config cannot be read.
  fn find_late_parents(&self, root: &str, source: &dyn LtxDocumentSource) -> XrfResult<Vec<LtxLateParent>>;
}
