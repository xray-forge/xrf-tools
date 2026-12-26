// Command domain of this crate as a token list. The application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so the file holds only the macro. Keep each
// wire name beside its Rust command path. `xrf-editor-core/src/ipc/domains.rs` describes the sections.
macro_rules! for_each_archives_domain {
  ($consumer:ident) => {
    $consumer! {
      archives => "archives" {
        close_subject => crate::browse::commands::close_subject::archives_close_subject,
        describe_resolution => crate::browse::commands::describe_resolution::archives_describe_resolution,
        describe_statistics => crate::browse::commands::describe_statistics::archives_describe_statistics,
        extract_directory => crate::browse::commands::extract_directory::archives_extract_directory,
        extract_file => crate::browse::commands::extract_file::archives_extract_file,
        list_overrides => crate::browse::commands::list_overrides::archives_list_overrides,
        list_shared_payloads => crate::browse::commands::list_shared_payloads::archives_list_shared_payloads,
        open_volumes => crate::browse::commands::open_volumes::archives_open_volumes,
        open_world => crate::browse::commands::open_world::archives_open_world,
        read_file => crate::browse::commands::read_file::archives_read_file,
        restore_subject => crate::browse::commands::restore_subject::archives_restore_subject,
        describe_file => crate::describe::commands::describe_file::archives_describe_file,
        describe_audio => crate::preview::commands::describe_audio::archives_describe_audio,
        describe_texture => crate::preview::commands::describe_texture::archives_describe_texture,
        describe_image => crate::preview::commands::describe_image::archives_describe_image,
        open_audio_preview => crate::preview::commands::open_audio_preview::archives_open_audio_preview,
        default_pack_config => crate::pack::commands::default_pack_config::archives_default_pack_config,
        export_pack_config => crate::pack::commands::export_pack_config::archives_export_pack_config,
        import_pack_config => crate::pack::commands::import_pack_config::archives_import_pack_config,
        list_pack_volumes => crate::pack::commands::list_pack_volumes::archives_list_pack_volumes,
        list_unstored_header_keys => crate::pack::commands::list_unstored_header_keys::archives_list_unstored_header_keys,
        pack_directory => crate::pack::commands::pack_directory::archives_pack_directory,
        compare_archives => crate::patch::commands::compare_archives::archives_compare_archives,
        default_patch_config => crate::patch::commands::default_patch_config::archives_default_patch_config,
        export_patch_config => crate::patch::commands::export_patch_config::archives_export_patch_config,
        import_patch_config => crate::patch::commands::import_patch_config::archives_import_patch_config,
        list_patch_volumes => crate::patch::commands::list_patch_volumes::archives_list_patch_volumes,
        patch_archives => crate::patch::commands::patch_archives::archives_patch_archives,
        unpack_directory => crate::unpack::commands::unpack_directory::archives_unpack_directory,
      }
      // Entries of the open subject by session and name: the stored bytes of a sound or a picture, and a texture
      // decoded into a picture.
      @bulk {
        read_entry(sessionId: "SessionId", name: "string") => crate::preview::routes::read_entry::archives_read_entry,
        read_texture(sessionId: "SessionId", name: "string") => crate::preview::routes::read_texture::archives_read_texture,
      }
      @jobs {
        /// Job that compares two trees without writing.
        ARCHIVES_JOB_COMPARE => "compare",
        /// Job that extracts a directory of the open subject.
        ARCHIVES_JOB_EXTRACT => "extract",
        /// Job that packs a tree into volumes.
        ARCHIVES_JOB_PACK => "pack",
        /// Job that publishes the difference between two trees as patch volumes.
        ARCHIVES_JOB_PATCH => "patch",
        /// Job that unpacks a whole volume set.
        ARCHIVES_JOB_UNPACK => "unpack",
      }
    }
  };
}
