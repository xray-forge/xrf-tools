use std::sync::{Arc, PoisonError, RwLock};

use xrf_collections::HashMap;
use xrf_vfs::XraySearch;

use crate::surface::{XraySurfaceScript, XraySurfaceScriptFile};

/// The renderer scripts one resolver has read, by shader name, each read and parsed once for as long as the resolver
/// lives: a level asks for the same few scripts surface after surface, and the engine compiles each shader once by
/// name. A name the roots answer with no script, or with one that does not parse, is remembered as none.
#[derive(Default)]
pub(crate) struct XraySurfaceScripts {
  loaded: RwLock<HashMap<String, Option<Arc<XraySurfaceScriptFile>>>>,
}

impl XraySurfaceScripts {
  /// The script `shader_name` resolves to in `search`, read the first time it is asked for.
  pub(crate) fn get(&self, search: &XraySearch, shader_name: &str) -> Option<Arc<XraySurfaceScriptFile>> {
    // A poisoned map holds only whole entries: each is inserted complete, after its script was read.
    if let Some(loaded) = self
      .loaded
      .read()
      .unwrap_or_else(PoisonError::into_inner)
      .get(shader_name)
    {
      return loaded.clone();
    }

    let loaded: Option<Arc<XraySurfaceScriptFile>> = XraySurfaceScript::load(search, shader_name).map(Arc::new);

    self
      .loaded
      .write()
      .unwrap_or_else(PoisonError::into_inner)
      .insert(shader_name.to_owned(), loaded.clone());

    loaded
  }
}
