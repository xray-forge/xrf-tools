pub(crate) const ROOT_SECTION: &str = "";

/// File name of the root config the engine loads.
pub const SYSTEM_LTX_FILENAME: &str = "system.ltx";

/// Logical path of the root config in the game's data.
pub const SYSTEM_LTX_LOGICAL_PATH: &str = "configs\\system.ltx";

pub(crate) const LTX_SYMBOL_COMMENT: char = ';';

pub(crate) const LTX_SYMBOL_INHERIT: char = ':';

pub(crate) const LTX_SYMBOL_INCLUDE: char = '#';

/// Symbol that makes an `#include` a mask over a directory.
///
/// A mask expands to the configs that exist, while a plain name expands to itself whether or not the file exists.
pub const LTX_SYMBOL_INCLUDE_WILDCARD: char = '*';

/// First character of a field that tells the tools about its section, such as `$schema`, and the engine nothing.
pub const LTX_SYMBOL_METADATA: char = '$';

pub(crate) const LTX_SYMBOL_SECTION_OPEN: char = '[';

pub(crate) const LTX_SYMBOL_SECTION_CLOSE: char = ']';

/// Path a diagnostic shows for an `Ltx` that was not read from a file.
pub(crate) const VIRTUAL_LTX_PATH: &str = "virtual";

/// Line break of a canonical rewrite, the engine's own.
pub(crate) const LTX_LINE_SEPARATOR: &str = "\r\n";

/// Separator between a key and its value in a canonical rewrite.
pub(crate) const DEFAULT_KV_SEPARATOR: &str = " = ";

/// Separator after a key with an empty value in a canonical rewrite.
pub(crate) const EMPTY_VALUE_KV_SEPARATOR: &str = " =";
