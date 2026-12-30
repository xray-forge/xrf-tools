// Command domain of this crate as a token list. The application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so the file holds only the macro. Keep each
// wire name beside its Rust command path. `xrf-editor-core/src/ipc/domains.rs` describes the sections.
macro_rules! for_each_xray_gamedata_domain {
  ($consumer:ident) => {
    $consumer! {
      xray_gamedata => "xray-gamedata" {
        compile => crate::commands::compile::xray_gamedata_compile,
        decompile => crate::commands::decompile::xray_gamedata_decompile,
        survey => crate::commands::survey::xray_gamedata_survey,
        verify_project => crate::commands::verify_project::xray_gamedata_verify_project,
      }
      @jobs {
        /// Job that compiles a rawdata tree into a gamedata.
        XRAY_GAMEDATA_JOB_COMPILE => "compile",
        /// Job that decompiles a gamedata into a rawdata tree.
        XRAY_GAMEDATA_JOB_DECOMPILE => "decompile",
        /// Job that verifies a gamedata project.
        XRAY_GAMEDATA_JOB_VERIFY => "verify",
      }
    }
  };
}
