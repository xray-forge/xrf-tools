//! A level's compile: what it reads and how it runs, its steps and report, and the compiler running the steps on
//! files in memory or on a level's directory.

pub(crate) mod compile_pipeline;
pub(crate) mod compiler_output;
pub(crate) mod level_compilation;
pub(crate) mod level_compile_context;
pub(crate) mod level_compile_phase;
pub(crate) mod level_compile_phases;
pub(crate) mod level_compile_plan;
pub(crate) mod level_compile_report;
pub(crate) mod level_compile_request;
pub(crate) mod level_compile_settings;
pub(crate) mod level_compile_sources;
pub(crate) mod level_compile_step;
pub(crate) mod level_compile_step_output;
pub(crate) mod level_compile_step_report;
pub(crate) mod level_compile_step_run;
pub(crate) mod level_compiler;
pub(crate) mod level_compiler_directory;
pub(crate) mod prepared_level_compile;
