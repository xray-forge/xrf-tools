use std::borrow::Cow;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use specta::datatype::Function;
use specta_typescript::{Error, Exporter, FrameworkExporter, Typescript};
use tauri_specta::{BuilderConfiguration, ErrorHandlingMode, LanguageExt};

use crate::collected::{CollectedCommands, SpectaCommand};
use crate::typescript::TypeScriptFormat;

/// The language a builder is exported through, which writes nothing: it collects the plugin's commands, and every type
/// they reference, from the builder's own function data.
pub(crate) struct CommandTypescript<'a> {
  pub collected: &'a mut CollectedCommands,
}

impl LanguageExt for CommandTypescript<'_> {
  type Error = Error;

  fn export(self, config: &BuilderConfiguration, _path: &Path) -> Result<(), Self::Error> {
    Self::assert_supported(config)?;

    let commands: Vec<SpectaCommand> = Self::read_commands(config)?;

    self.collected.types.extend(&config.types);
    self
      .collected
      .plugins
      .insert(config.plugin_name.unwrap_or_default().to_string(), commands);

    Ok(())
  }
}

impl CommandTypescript<'_> {
  /// The commands `config` declares, their types rendered as the exporter references them.
  ///
  /// Only an exporter's runtime callback is handed the exporter that applies the format to a type it references, so the
  /// commands are read in one, and the types the export writes beside it are dropped.
  fn read_commands(config: &BuilderConfiguration) -> Result<Vec<SpectaCommand>, Error> {
    let functions: Vec<Function> = config.commands.clone();
    let read: Arc<Mutex<Option<Vec<SpectaCommand>>>> = Arc::new(Mutex::new(None));
    let exporter: Exporter = Exporter::from(Typescript::default()).framework_runtime({
      let read: Arc<Mutex<Option<Vec<SpectaCommand>>>> = Arc::clone(&read);

      move |exporter: FrameworkExporter<'_>| {
        let commands: Vec<SpectaCommand> = functions
          .iter()
          .map(|function| SpectaCommand::read(function, &exporter))
          .collect::<Result<Vec<SpectaCommand>, Error>>()?;

        *read.lock().unwrap_or_else(PoisonError::into_inner) = Some(commands);

        Ok(Cow::Borrowed(""))
      }
    });

    exporter.export(&config.types, TypeScriptFormat::default())?;

    let commands: Option<Vec<SpectaCommand>> = read.lock().unwrap_or_else(PoisonError::into_inner).take();

    commands.ok_or_else(|| {
      Error::framework(
        "Specta read no commands",
        format!(
          "its exporter never reached the runtime of the `{}` plugin",
          config.plugin_name.unwrap_or_default()
        ),
      )
    })
  }

  /// Fails on a builder whose wrappers would need what is not rendered here: typed errors, serde phases, wide
  /// integers, events, semantic types or constants.
  fn assert_supported(config: &BuilderConfiguration) -> Result<(), Error> {
    let is_supported: bool = config.error_handling == ErrorHandlingMode::Throw
      && config.disable_serde_phases
      && config.dangerously_cast_bigints_to_number
      && config.semantic_types.is_none()
      && config.events.is_empty()
      && config.constants.is_empty();

    if is_supported {
      return Ok(());
    }

    Err(Error::framework(
      "A builder is configured otherwise than its wrappers are rendered for",
      format!(
        "the `{}` builder must throw on error, disable serde phases, cast big integers to numbers, and declare no \
         events, semantic types or constants",
        config.plugin_name.unwrap_or_default()
      ),
    ))
  }
}
