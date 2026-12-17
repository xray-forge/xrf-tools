//! The command surface the webview calls into, and everything derived from it.
//!
//! `registry` composes what every plugin crate declares: the inline plugins and their permissions at build time, and the
//! transport routes and job kinds at run time. `bindings` drives the same surface through `xrf-ipc-typescript` to write
//! the frontend's mirrors, and exists only in a test build because that is the harness it is run from.

/// Every plugin crate whose registry the application composes, written once for everything collected from them at run
/// time. The build script declares the same crates from their `domains.rs` files, since it compiles none of them; the
/// registry's tests hold both, and the plugins set up, to the inline plugins it declared.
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
      xrf_editor_gamedata,
      xrf_editor_items,
      xrf_editor_levels,
      xrf_editor_spawn,
      xrf_editor_sprite_equipment,
      xrf_editor_system,
      xrf_editor_textures,
      xrf_editor_translations,
      xrf_editor_visuals
    )
  };
}

#[cfg(all(test, feature = "typescript-bindings"))]
pub(crate) mod bindings;
pub(crate) mod registry;
