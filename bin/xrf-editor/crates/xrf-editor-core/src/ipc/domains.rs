// Command domains of this crate's plugins, as a token list. The application's build script includes this file to
// declare the plugins and their permissions, so it must hold the macro alone. Each wire name stands beside its Rust
// command path. After its typed commands, a domain may have these sections, in this order. A `@raw` or `@bulk` entry
// also names its TypeScript arguments, because Specta cannot write its wrapper.
// - `@raw`: commands returning a small `tauri::ipc::Response`, dispatched and permitted like any command. No domain
//   declares one today.
// - `@bulk`: routes returning large bytes, served by the loopback transport so they never block the window's thread. A
//   route function takes the application and a request deserialized from the arguments.
// - `@jobs`: job kinds, each a documented constant that starts with the domain's name (`ARCHIVES_JOB_PACK => "pack"`).
//   The plugin name prefixes the wire name (`archives.pack`).
macro_rules! for_each_core_domain {
  ($consumer:ident) => {
    $consumer! {
      // Mounted roots of every domain, and the bytes of any asset in them. The domain that parses an asset gives it
      // meaning.
      assets => "assets" {
        commit_text => crate::plugins::assets::commands::commit_text::assets_commit_text,
        detect_engine => crate::plugins::assets::commands::detect_engine::assets_detect_engine,
        list_assets => crate::plugins::assets::commands::list_assets::assets_list_assets,
        probe_root => crate::plugins::assets::commands::probe_root::assets_probe_root,
        subscribe_changes => crate::plugins::assets::commands::subscribe_changes::assets_subscribe_changes,
      }
      @bulk {
        read_asset(roots: "XrayRoots", logicalPath: "string") => crate::plugins::assets::routes::read_asset::assets_read_asset,
        read_texture(roots: "XrayRoots", source: "AssetSource") => crate::plugins::assets::routes::read_texture::assets_read_texture,
      }
      // Running jobs of every domain: listing, watching and cancelling them.
      jobs => "jobs" {
        attach => crate::plugins::jobs::commands::attach::jobs_attach,
        cancel => crate::plugins::jobs::commands::cancel::jobs_cancel,
        list => crate::plugins::jobs::commands::list::jobs_list,
      }
      // Tools and windows that hold the open sessions, so closing one closes its sessions.
      sessions => "sessions" {
        bind => crate::plugins::sessions::commands::bind::sessions_bind,
        release_scope => crate::plugins::sessions::commands::release_scope::sessions_release_scope,
        retain_scopes => crate::plugins::sessions::commands::retain_scopes::sessions_retain_scopes,
      }
      // Address of the loopback transport, which serves the `@bulk` routes.
      transport => "transport" {
        get_endpoint => crate::plugins::transport::commands::get_endpoint::transport_get_endpoint,
      }
    }
  };
}
