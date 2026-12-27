use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_ltx::{
  Ltx, LtxDialect, LtxDocumentSource, LtxFieldOrigin, LtxLateParent, LtxProvenance, LtxResolution,
  LtxResolutionDiagnostic, LtxResolveRequest, LtxStandardDialect, Section,
};

use crate::discovery::dltx_discovery::DltxDiscovery;
use crate::load::dltx_load_result::DltxLoadResult;
use crate::load::dltx_loader::DltxLoader;
use crate::load::dltx_source_path::DltxSourcePath;
use crate::resolve::dltx_resolve_result::DltxResolveResult;
use crate::resolve::dltx_resolver::DltxResolver;

/// DLTX patch dialect of the extended engine.
///
/// It produces the values that engine loads and reports what the engine does silently. Do not use it for a vanilla
/// tree: base data resolves differently here even without patch files.
#[derive(Debug, Default)]
pub struct DltxDialect;

impl LtxDialect for DltxDialect {
  fn get_name(&self) -> &'static str {
    "dltx"
  }

  /// Returns true, since the extended engine lowercases section names; parents stay as written.
  fn is_folding_section_names(&self) -> bool {
    true
  }

  /// Returns the `mod_<base>_*.ltx` files, which patch another config rather than standing alone.
  ///
  /// Verified alone, every override in one would be reported as patching an undeclared section.
  fn plan_attachments(&self, roots: &[String], source: &dyn LtxDocumentSource) -> XrfResult<Vec<String>> {
    let mut attachments: Vec<String> = Vec::new();

    // Grouped by directory, since listing one walks every entry of the scope and gives the same answer for all its
    // configs.
    let mut by_directory: BTreeMap<&str, Vec<&str>> = BTreeMap::new();

    for root in roots {
      by_directory
        .entry(DltxSourcePath::directory_of(root))
        .or_default()
        .push(root);
    }

    for (directory, bases) in by_directory {
      let siblings: Vec<String> = source.list_file_names(directory)?;

      for base in bases {
        for attachment in DltxDiscovery::attachments_of(DltxSourcePath::file_name_of(base), &siblings) {
          attachments.push(DltxSourcePath::sibling_of(base, &attachment.name));
        }
      }
    }

    attachments.sort();
    attachments.dedup();

    Ok(attachments)
  }

  fn resolve(
    &self,
    root: &str,
    source: &dyn LtxDocumentSource,
    request: LtxResolveRequest,
  ) -> XrfResult<LtxResolution> {
    // Kept until the result is lowered, since it knows which file declared each section.
    let loaded: DltxLoadResult = DltxLoader::new(source).load(root)?;
    let resolved: DltxResolveResult = DltxResolver::new(&loaded)
      .with_provenance(request.is_with_provenance())
      .resolve_all()?;

    Ok(LtxResolution {
      diagnostics: Self::lower_diagnostics(&resolved),
      ltx: Self::lower_ltx(&resolved, &loaded, root),
      // The resolver knows each winning statement anyway, but building a map over every field is done only on request.
      provenance: if request.is_with_provenance() {
        Self::lower_provenance(&resolved)
      } else {
        LtxProvenance::default()
      },
    })
  }

  /// Returns nothing, since the extended engine resolves parents after it has read every file.
  fn find_late_parents(&self, _root: &str, _source: &dyn LtxDocumentSource) -> XrfResult<Vec<LtxLateParent>> {
    Ok(Vec::new())
  }
}

impl DltxDialect {
  /// Returns DLTX when `is_dltx` is set, and standard LTX otherwise.
  pub fn select(is_dltx: bool) -> Arc<dyn LtxDialect> {
    if is_dltx {
      Arc::new(Self)
    } else {
      Arc::new(LtxStandardDialect)
    }
  }

  /// Converts a DLTX resolution into the shared resolved config.
  ///
  /// Sections are sorted by name and fields by key, as the engine's own container orders them, while standard LTX keeps
  /// the authored order.
  fn lower_ltx(resolved: &DltxResolveResult, loaded: &DltxLoadResult, root: &str) -> Ltx {
    let mut ltx: Ltx = Ltx::new();
    // One handle per declaring file, since a config commonly declares hundreds of sections.
    let mut origins: BTreeMap<&str, Arc<str>> = BTreeMap::new();

    for (section, fields) in &resolved.sections {
      // Entered once and filled in place, which avoids a lookup per field.
      let target: &mut Section = ltx.entry(String::from(&**section)).or_insert_with(Default::default);

      // `insert_shared` keeps the loader's interned text, where `insert` would copy every key and value.
      target.reserve(fields.len());

      for (key, value) in fields {
        target.insert_shared(Arc::clone(key), Arc::clone(value));
      }

      // A section created by an override has no declaring file, and gets no origin.
      if let Some(declared_in) = loaded.section_files.get(&**section) {
        target.set_origin(Arc::clone(
          origins
            .entry(declared_in.as_str())
            .or_insert_with(|| Arc::from(declared_in.as_str())),
        ));
      }
    }

    ltx.set_source_paths(root);
    ltx.shrink_to_fit();

    ltx
  }

  /// Converts the winning statement of every resolved field, patched or not, into shared provenance.
  fn lower_provenance(resolved: &DltxResolveResult) -> LtxProvenance {
    let mut provenance: LtxProvenance = LtxProvenance::default();

    // The names are handles the loader interned, so nothing is copied. Deleted sections were already forgotten, and a
    // missing parent has no fields.
    for (section, origins) in resolved.provenance.iter() {
      for (key, origin) in origins {
        provenance.insert(
          Arc::clone(section),
          Arc::clone(key),
          LtxFieldOrigin::Loaded {
            depth: origin.depth,
            file: Arc::clone(&origin.file),
            operation: Box::from(origin.operation.as_prefix()),
          },
        );
      }
    }

    provenance
  }

  /// Converts the warnings; anything the engine refuses to start on was already returned as an error.
  fn lower_diagnostics(resolved: &DltxResolveResult) -> Vec<LtxResolutionDiagnostic> {
    resolved
      .diagnostics
      .iter()
      .map(|diagnostic| LtxResolutionDiagnostic {
        engine_behaviour: diagnostic.engine_behaviour.clone(),
        file: diagnostic.file.clone(),
        message: diagnostic.message.clone(),
        section: diagnostic.section.clone(),
      })
      .collect()
  }
}
