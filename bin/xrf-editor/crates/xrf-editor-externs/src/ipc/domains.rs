// Command domain of this crate as a token list. The application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so the file holds only the macro. Keep each
// wire name beside its Rust command path. `xrf-editor-core/src/ipc/domains.rs` describes the sections.
macro_rules! for_each_externs_domain {
  ($consumer:ident) => {
    $consumer! {
      externs => "externs" {
        close_project => crate::commands::close_project::externs_close_project,
        export_manifest => crate::commands::export_manifest::externs_export_manifest,
        get_source => crate::commands::get_source::externs_get_source,
        open_project => crate::commands::open_project::externs_open_project,
        restore_project => crate::commands::restore_project::externs_restore_project,
      }
    }
  };
}
