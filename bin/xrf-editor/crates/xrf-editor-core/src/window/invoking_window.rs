use tauri::Runtime;
use tauri::ipc::{CommandArg, CommandItem, InvokeError};

/// Label of the window that invoked a command.
///
/// Tauri injects this argument from the invoke, so a page cannot act for another window. A command generic over the
/// runtime cannot take a `WebviewWindow`, which is bound to one runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvokingWindow(String);

impl InvokingWindow {
  /// Returns the window's label.
  pub fn get_label(&self) -> &str {
    &self.0
  }
}

impl<'de, R: Runtime> CommandArg<'de, R> for InvokingWindow {
  fn from_command(command: CommandItem<'de, R>) -> Result<Self, InvokeError> {
    Ok(Self(command.message.webview_ref().window().label().to_owned()))
  }
}

/// Omitted from the command's generated signature, like Tauri's own injected arguments.
#[cfg(feature = "typescript-bindings")]
impl specta::function::FunctionArg for InvokingWindow {
  fn to_datatype(_: &mut specta::Types) -> Option<specta::datatype::DataType> {
    None
  }
}
