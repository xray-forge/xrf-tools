#![doc = include_str!("../README.md")]

pub(crate) mod description;
pub(crate) mod game_attach;
pub(crate) mod launch;
pub(crate) mod line;

#[cfg(test)]
mod tests;

pub use crate::description::console::game_console_command_description::GameConsoleCommandDescription;
pub use crate::description::console::game_console_description::GameConsoleDescription;
pub use crate::description::definition::game_definition_kind_description::GameDefinitionKindDescription;
pub use crate::description::definition::game_definition_part_description::GameDefinitionPartDescription;
pub use crate::description::definition::game_definition_variant_description::GameDefinitionVariantDescription;
pub use crate::description::definition::game_definition_variants_description::GameDefinitionVariantsDescription;
pub use crate::description::definition::game_part_container::GamePartContainer;
pub use crate::description::field::game_field_description::GameFieldDescription;
pub use crate::description::field::game_field_shape::GameFieldShape;
pub use crate::description::field::game_value_description::GameValueDescription;
pub use crate::description::field::game_word_description::GameWordDescription;
pub use crate::description::game_availability::GameAvailability;
pub use crate::description::game_description::GameDescription;
pub use crate::description::game_description_digest::GameDescriptionDigest;
pub use crate::description::game_environment_variable_description::GameEnvironmentVariableDescription;
pub use crate::description::game_read_description::GameReadDescription;
pub use crate::description::launch::game_launch_description::GameLaunchDescription;
pub use crate::description::launch::game_launch_option_description::GameLaunchOptionDescription;
pub use crate::description::launch::game_launch_verb_description::GameLaunchVerbDescription;
pub use crate::description::script::game_script_constant_description::GameScriptConstantDescription;
pub use crate::description::script::game_script_description::GameScriptDescription;
pub use crate::description::script::game_script_event_description::GameScriptEventDescription;
pub use crate::description::script::game_script_event_field_description::GameScriptEventFieldDescription;
pub use crate::description::script::game_script_function_description::GameScriptFunctionDescription;
pub use crate::description::script::game_script_function_kind::GameScriptFunctionKind;
pub use crate::description::script::game_script_object_type_description::GameScriptObjectTypeDescription;
pub use crate::description::script::game_script_result_description::GameScriptResultDescription;
pub use crate::description::script::game_script_side_description::GameScriptSideDescription;
pub use crate::description::script::game_script_subject_description::GameScriptSubjectDescription;
pub use crate::description::setting::game_setting_description::GameSettingDescription;
pub use crate::description::setting::game_settings_description::GameSettingsDescription;
pub use crate::game_attach::GameAttach;
pub use crate::launch::game_launch::GameLaunch;
pub use crate::launch::game_launch_mode::GameLaunchMode;
pub use crate::launch::game_launch_window_input::GameLaunchWindowInput;
pub use crate::line::arguments::game_capture_mode::GameCaptureMode;
pub use crate::line::arguments::game_input::GameInput;
pub use crate::line::arguments::wait::game_wait_flow::GameWaitFlow;
pub use crate::line::arguments::wait::game_wait_request::GameWaitRequest;
pub use crate::line::arguments::wait::game_wait_until::GameWaitUntil;
pub use crate::line::game_console_result::GameConsoleResult;
pub use crate::line::game_describe_result::GameDescribeResult;
pub use crate::line::game_error_code::GameErrorCode;
pub use crate::line::game_event::GameEvent;
pub use crate::line::game_line::GameLine;
pub use crate::line::game_request::GameRequest;
pub use crate::line::game_request_kind::GameRequestKind;
pub use crate::line::game_response::GameResponse;
