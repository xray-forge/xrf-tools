pub(crate) const ROOT_SECTION: &str = "";

pub const LTX_SCHEME_FIELD: &str = "$scheme";

pub(crate) const LTX_SCHEME_STRICT_FIELD: &str = "$strict";

/// File name of a scheme file.
pub const LTX_SCHEME_LTX_FILENAME: &str = "scheme.ltx";

/// File name of the root config the engine loads.
pub const SYSTEM_LTX_FILENAME: &str = "system.ltx";

/// Logical path of the root config in the game's data.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const SYSTEM_LTX_LOGICAL_PATH: &str = "configs\\system.ltx";

/// File name suffix of a scheme file, `*.scheme.ltx`.
pub const LTX_SCHEME_EXTENSION: &str = ".scheme.ltx";

pub(crate) const LTX_SYMBOL_COMMENT: char = ';';

pub(crate) const LTX_SYMBOL_INHERIT: char = ':';

pub(crate) const LTX_SYMBOL_INCLUDE: char = '#';

/// Symbol that makes an `#include` a mask over a directory.
///
/// A mask expands to the configs that exist, while a plain name expands to itself whether or not the file exists.
pub const LTX_SYMBOL_INCLUDE_WILDCARD: char = '*';

pub const LTX_SYMBOL_SCHEME: char = '$';

pub const LTX_SYMBOL_ANY: &str = "*";

pub(crate) const LTX_SYMBOL_SECTION_OPEN: char = '[';

pub(crate) const LTX_SYMBOL_SECTION_CLOSE: char = ']';

pub(crate) const LTX_SYMBOL_OPTIONAL: char = '?';

pub(crate) const LTX_SYMBOL_ARRAY: &str = "[]";

/// Path a diagnostic shows for an `Ltx` that was not read from a file.
pub(crate) const VIRTUAL_LTX_PATH: &str = "virtual";

/// Line break of a canonical rewrite, the engine's own.
pub(crate) const LTX_LINE_SEPARATOR: &str = "\r\n";

/// Separator between a key and its value in a canonical rewrite.
pub(crate) const DEFAULT_KV_SEPARATOR: &str = " = ";

/// Separator after a key with an empty value in a canonical rewrite.
pub(crate) const EMPTY_VALUE_KV_SEPARATOR: &str = " =";
