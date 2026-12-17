// This crate's command domain, as a token list: the application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so it holds the macro alone. Keep each
// wire name beside its Rust command path; `xrf_editor_core::ipc` describes the sections.
macro_rules! for_each_items_domain {
  ($consumer:ident) => {
    $consumer! {
      items => "items" {
        list_items => crate::commands::list_items::items_list_items,
      }
    }
  };
}
