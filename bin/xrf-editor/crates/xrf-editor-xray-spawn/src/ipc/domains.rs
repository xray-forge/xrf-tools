// Command domain of this crate as a token list. The application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so the file holds only the macro. Keep each
// wire name beside its Rust command path. `xrf-editor-core/src/ipc/domains.rs` describes the sections.
macro_rules! for_each_xray_spawn_domain {
  ($consumer:ident) => {
    $consumer! {
      xray_spawn => "xray-spawn" {
        build_spawn => crate::commands::build_spawn::xray_spawn_build_spawn,
        close_file => crate::commands::close_file::xray_spawn_close_file,
        list_levels => crate::commands::list_levels::xray_spawn_list_levels,
        open_file => crate::commands::open_file::xray_spawn_open_file,
        pack_file => crate::commands::pack_file::xray_spawn_pack_file,
        read_chunk => crate::commands::read_chunk::xray_spawn_read_chunk,
        restore_file => crate::commands::restore_file::xray_spawn_restore_file,
        save_file => crate::commands::save_file::xray_spawn_save_file,
        save_unpacked_directory => crate::commands::save_unpacked_directory::xray_spawn_save_unpacked_directory,
        unpack_file => crate::commands::unpack_file::xray_spawn_unpack_file,
      }
      @jobs {
        /// Job that builds a game spawn from a game's levels.
        XRAY_SPAWN_JOB_BUILD => "build",
        /// Job that packs a directory of spawn chunks into one file.
        XRAY_SPAWN_JOB_PACK => "pack",
        /// Job that unpacks a spawn file into a directory of chunks.
        XRAY_SPAWN_JOB_UNPACK => "unpack",
      }
    }
  };
}
