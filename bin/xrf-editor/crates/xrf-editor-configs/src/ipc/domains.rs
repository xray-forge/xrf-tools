// Command domain of this crate as a token list. The application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so the file holds only the macro. Keep each
// wire name beside its Rust command path. `xrf-editor-core/src/ipc/domains.rs` describes the sections.
macro_rules! for_each_configs_domain {
  ($consumer:ident) => {
    $consumer! {
      configs => "configs" {
        check_directory_format => crate::commands::check_directory_format::configs_check_directory_format,
        close_project => crate::commands::close_project::configs_close_project,
        find_declarations => crate::commands::find_declarations::configs_find_declarations,
        format_directory => crate::commands::format_directory::configs_format_directory,
        list_findings => crate::commands::list_findings::configs_list_findings,
        list_resolved_sections => crate::commands::list_resolved_sections::configs_list_resolved_sections,
        open_project => crate::commands::open_project::configs_open_project,
        read_document => crate::commands::read_document::configs_read_document,
        read_resolved_sections => crate::commands::read_resolved_sections::configs_read_resolved_sections,
        read_section_schema => crate::commands::read_section_schema::configs_read_section_schema,
        restore_project => crate::commands::restore_project::configs_restore_project,
        verify_directory => crate::commands::verify_directory::configs_verify_directory,
      }
      @jobs {
        /// Checking that a directory's configs are formatted, writing nothing.
        CONFIGS_JOB_CHECK_FORMAT => "check-format",
        /// Formatting a directory's configs as one commit.
        CONFIGS_JOB_FORMAT => "format",
        /// Verifying a directory's configs.
        CONFIGS_JOB_VERIFY => "verify",
      }
    }
  };
}
