//! Compile of rawdata into gamedata.

mod asset_rule_timing;
mod compile_plan;
mod compile_run;
mod compile_selection;
mod compile_trees;
mod compile_unit;
mod compiled_unit;
mod early_level_part;
mod early_start;
mod game_spawn_compile;
mod gamedata_compile_options;
mod gamedata_compile_result;
mod gamedata_compile_timings;
mod gamedata_compiler;
mod gamedata_compiler_survey;
mod gamedata_profile;
mod gamedata_survey;
mod gamedata_survey_row;
mod gamedata_targets;
mod incremental_compile;
mod level_compile;
mod level_part_timing;
mod level_step_timing;
mod recorded_unit;
mod settled_level;
mod settled_unit;

pub use asset_rule_timing::AssetRuleTiming;
#[cfg(test)]
pub(crate) use compile_run::CompileRun;
pub use gamedata_compile_options::GamedataCompileOptions;
pub use gamedata_compile_result::GamedataCompileResult;
pub use gamedata_compile_timings::GamedataCompileTimings;
pub use gamedata_compiler::GamedataCompiler;
pub use gamedata_profile::GamedataProfile;
pub use gamedata_survey::GamedataSurvey;
pub use gamedata_survey_row::GamedataSurveyRow;
pub use gamedata_targets::GamedataTargets;
pub use level_part_timing::LevelPartTiming;
pub use level_step_timing::LevelStepTiming;
