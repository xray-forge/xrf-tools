use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_ltx::{
  Ltx, LtxDialect, LtxDocumentSource, LtxFieldOrigin, LtxProvenance, LtxResolution, LtxResolutionDiagnostic,
  LtxResolveRequest, LtxStandardDialect, Section,
};

use crate::discovery::dltx_discovery::DltxDiscovery;
use crate::load::dltx_load_result::DltxLoadResult;
use crate::load::dltx_loader::DltxLoader;
use crate::load::dltx_source_path::DltxSourcePath;
use crate::resolve::dltx_resolve_result::DltxResolveResult;
use crate::resolve::dltx_resolver::DltxResolver;

/// The Monolith and Anomaly DLTX patch dialect.
///
/// Reproduces the values that engine loads, and says what it does silently. Not vanilla LTX: base data resolves
/// differently here even with no patch file present, so this is never the right choice for a vanilla or OpenXRay
/// tree.
#[derive(Debug, Default)]
pub struct DltxDialect;

impl LtxDialect for DltxDialect {
  fn get_name(&self) -> &'static str {
    "dltx"
  }

  /// Yes: the loader lowercases section names, as Monolith's engine does; parents stay as written.
  fn is_folding_section_names(&self) -> bool {
    true
  }

  /// The `mod_<base>_*.ltx` files, which patch another config rather than standing alone.
  ///
  /// Without this a patch file would be verified as though it were a config in its own right, and every override in
  /// it would be reported as patching a section nothing declares.
  fn plan_attachments(&self, roots: &[String], source: &dyn LtxDocumentSource) -> XrfResult<Vec<String>> {
    let mut attachments: Vec<String> = Vec::new();

    // Grouped, because a listing is not cheap: it walks every entry the scope holds, so asking once per config asked
    // 3,126 times for the 137 answers an Anomaly tree has. What a config's mod files are named depends only on the
    // directory it sits in.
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
    // Kept until the result is lowered, because the load result is what knows which file declared each section, and
    // dropped here rather than retained.
    let loaded: DltxLoadResult = DltxLoader::new(source).load(root)?;
    let resolved: DltxResolveResult = DltxResolver::new(&loaded)
      .with_provenance(request.is_with_provenance())
      .resolve_all()?;

    Ok(LtxResolution {
      diagnostics: Self::lower_diagnostics(&resolved),
      ltx: Self::lower_ltx(&resolved, &loaded, root),
      // The resolver tracks the winning statement either way - it has to, to pick one - but folding that into a map
      // over every field of the tree is the caller's cost to ask for. An Anomaly sweep resolves thousands of roots
      // and reads none of it.
      provenance: if request.is_with_provenance() {
        Self::lower_provenance(&resolved)
      } else {
        LtxProvenance::default()
      },
    })
  }
}

impl DltxDialect {
  /// The dialect a caller resolves configs under, given whether they opted into DLTX.
  ///
  /// Chosen once, where a binary reads its `--dltx` flag, so the crates resolving values never depend on this one.
  pub fn select(is_dltx: bool) -> Arc<dyn LtxDialect> {
    if is_dltx {
      Arc::new(Self)
    } else {
      Arc::new(LtxStandardDialect)
    }
  }

  /// Lowers a DLTX resolution into the shared resolved shape.
  ///
  /// Sections arrive sorted by name and fields by key, which is the order the engine's own container ends up in and
  /// therefore part of matching it. Standard LTX keeps the authored order instead.
  fn lower_ltx(resolved: &DltxResolveResult, loaded: &DltxLoadResult, root: &str) -> Ltx {
    let mut ltx: Ltx = Ltx::new();
    // One handle per declaring file rather than one per section: a config commonly declares hundreds.
    let mut origins: BTreeMap<&str, Arc<str>> = BTreeMap::new();

    for (section, fields) in &resolved.sections {
      // Entered once and filled in place, rather than looked up again and its name cloned for every value it holds.
      let target: &mut Section = ltx.entry(String::from(&**section)).or_insert_with(Default::default);

      // Shared rather than inserted as text: the loader interned every key and value once, and `insert` would
      // allocate a second copy of each - two per field, over half a million of them on an Anomaly root.
      target.reserve(fields.len());

      for (key, value) in fields {
        target.insert_shared(Arc::clone(key), Arc::clone(value));
      }

      // A section an override created without a base declaration has no declaring file, and says so rather than
      // naming the root that resolved it.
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

  /// Which statement won each resolved field.
  ///
  /// Every field gets one, not only a patched one: the point of the record is that a value can be accounted for, and
  /// "the base file wrote it and nothing contested it" is as much an answer as naming a `mod_*.ltx`. Winning files are
  /// shared by name, because one file commonly wins hundreds of fields.
  fn lower_provenance(resolved: &DltxResolveResult) -> LtxProvenance {
    let mut provenance: LtxProvenance = LtxProvenance::default();

    // Every name here is already a handle the loader interned - the section, the key, and the winning file - so this
    // fold copies nothing and only decides what belongs where. The record holds exactly the resolved fields: a deleted
    // section was forgotten, and a fabricated parent has no fields to explain.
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

  /// Warnings only. Anything the engine refuses to start on already came back as an error.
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
