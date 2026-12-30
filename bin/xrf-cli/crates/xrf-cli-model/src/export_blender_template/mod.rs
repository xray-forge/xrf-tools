//! Template that sets Blender up for the models.

pub(crate) mod blender_template;
pub(crate) mod command;
pub(crate) mod stored_zip;

#[cfg(test)]
mod tests;

pub(crate) use command::ExportBlenderTemplateCommand;
