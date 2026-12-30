//! Command surface called by the webview, and everything derived from it.
//!
//! `registry` joins what every plugin crate declares: inline plugins and permissions at build time, transport routes
//! and job kinds at run time. `bindings` writes the frontend's mirrors of it through `xrf-ipc-typescript`, and exists
//! only in test builds, which run it.

/// Passes every plugin crate to `$consumer`, for everything collected from them at run time.
///
/// The build script lists the same crates by their `domains.rs` files, since it compiles none of them. The registry's
/// tests check both lists, and the plugins set up, against the inline plugins it declared.
macro_rules! for_each_plugin_crate {
  ($consumer:ident) => {
    $consumer!(
      xrf_editor_core,
      xrf_editor_render,
      xrf_editor_audio,
      xrf_editor_archives,
      xrf_editor_configs,
      xrf_editor_dialogs,
      xrf_editor_externs,
      xrf_editor_items,
      xrf_editor_levels,
      xrf_editor_sprite_equipment,
      xrf_editor_system,
      xrf_editor_textures,
      xrf_editor_translations,
      xrf_editor_visuals,
      xrf_editor_xray_gamedata,
      xrf_editor_xray_spawn
    )
  };
}

#[cfg(all(test, feature = "typescript-bindings"))]
pub(crate) mod bindings;
pub(crate) mod registry;
