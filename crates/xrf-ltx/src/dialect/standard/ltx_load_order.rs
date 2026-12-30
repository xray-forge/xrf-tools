use xrf_collections::HashSet;
use xrf_error::XrfResult;

use crate::dialect::LtxLateParent;
use crate::document::{LtxCheck, LtxDocument, LtxItemKind};
use crate::ltx::Ltx;
use crate::source::{LtxDocumentSource, LtxIncludeChain};
use crate::syntax::fold_section_name;

/// Walk of a root and its includes in the order the engine loads them, to find parents named before they are loaded.
///
/// The engine copies a parent's fields when it reads the child's header, and has a section only once the next header or
/// the end of its file closes it. So a section above an `#include` is no parent to that file's sections until then.
pub(crate) struct LtxLoadOrder<'a> {
  source: &'a dyn LtxDocumentSource,
  chain: LtxIncludeChain,
  /// Sections closed so far.
  loaded: HashSet<String>,
  late: Vec<LtxLateParent>,
}

impl<'a> LtxLoadOrder<'a> {
  /// Returns each parent of a resolved root that the engine has not loaded where the child names it.
  ///
  /// # Errors
  ///
  /// Returns an error when a config cannot be read, an include cannot be resolved, or includes form a loop.
  pub(crate) fn find_late_parents(root: &str, source: &'a dyn LtxDocumentSource) -> XrfResult<Vec<LtxLateParent>> {
    let Some(document) = source.read_document(root)? else {
      return Ok(Vec::new());
    };

    if document.skipped_checks.contains(&LtxCheck::Inheritance) {
      return Ok(Vec::new());
    }

    let mut order: Self = Self {
      source,
      chain: LtxIncludeChain::default(),
      loaded: HashSet::default(),
      late: Vec::new(),
    };

    order.load(root, &document)?;

    Ok(order.late)
  }

  /// Walks one config, and each file it includes where the `#include` stands.
  fn load(&mut self, logical_path: &str, document: &LtxDocument) -> XrfResult {
    let mut open: Option<String> = None;

    self.chain.enter(logical_path)?;

    for item in document.get_items() {
      match &item.kind {
        LtxItemKind::Include { path, .. } => {
          for included in self
            .source
            .resolve_include(Ltx::directory_of(logical_path), path.as_ref())?
          {
            // A missing include merges nothing, as in the resolution.
            if let Some(document) = self.source.read_document(&included)? {
              self.load(&included, &document)?;
            }
          }
        }
        LtxItemKind::Section { name, parents, .. } => {
          self.loaded.extend(open.take());

          let name: String = fold_section_name(name.as_ref()).into_owned();

          for parent in parents {
            let parent: &str = parent.as_ref();

            if !self.loaded.contains(&*fold_section_name(parent)) {
              self.late.push(LtxLateParent {
                file: String::from(logical_path),
                child: name.clone(),
                parent: String::from(parent),
              });
            }
          }

          open = Some(name);
        }
        LtxItemKind::Comment { .. } | LtxItemKind::Key { .. } => {}
      }
    }

    self.loaded.extend(open);
    self.chain.leave();

    Ok(())
  }
}
