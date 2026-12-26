//! Info portions check, over every place that declares, gives, takes or reads one.

pub(crate) mod info_portion_mention;
pub(crate) mod info_portion_place;
pub(crate) mod info_portion_role;
pub(crate) mod info_portion_script_functions;
pub(crate) mod info_portion_script_names;
pub(crate) mod info_portion_spelling;
pub(crate) mod info_portion_table;
pub(crate) mod info_portion_uses;
pub(crate) mod info_portions_verifier;
pub(crate) mod verify_info_portions_result;

#[cfg(test)]
mod tests;
