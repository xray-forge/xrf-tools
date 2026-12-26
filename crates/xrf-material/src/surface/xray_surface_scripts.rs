use std::sync::{Arc, PoisonError, RwLock};

use xrf_collections::HashMap;
use xrf_vfs::XraySearch;

use crate::surface::{XraySurfaceScript, XraySurfaceScriptFile};

/// Cache of the renderer scripts a resolver has read, by shader name.
///
/// Each script is read and parsed once, as the engine compiles each shader once. A name without a script that parses is
/// remembered as `None`.
#[derive(Default)]
pub(crate) struct XraySurfaceScripts {
  loaded: RwLock<HashMap<String, Option<Arc<XraySurfaceScriptFile>>>>,
}

impl XraySurfaceScripts {
  /// Returns the script of a shader name, reading it on first use.
  pub(crate) fn get(&self, search: &XraySearch, shader_name: &str) -> Option<Arc<XraySurfaceScriptFile>> {
    // A poisoned map is still valid, because entries are inserted only once complete.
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
