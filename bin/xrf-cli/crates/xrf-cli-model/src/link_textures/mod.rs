//! Return of the texture references that an editor replaced by pictures.

pub(crate) mod buffer_users;
pub(crate) mod command;
pub(crate) mod file_link;
pub(crate) mod texture_link_report;
pub(crate) mod texture_linker;

#[cfg(test)]
mod tests;

pub(crate) use command::LinkTexturesCommand;
