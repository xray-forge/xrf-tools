use std::borrow::Cow;

use specta::Types;
use specta::datatype::{DataType, Deprecated, Function, NamedReference, NamedReferenceType, Reference};
use specta_typescript::{Error, FrameworkExporter};
use xrf_text::format_camel_case;

use crate::collected::CommandParameter;
use crate::typescript::TypeScriptSyntax;

/// Typed command as its builder registered it, with its types rendered by Specta.
#[derive(Clone, Debug)]
pub(crate) struct SpectaCommand {
  /// Wire name of the command (`open_level`), from its `#[tauri::command(rename)]`.
  pub name: String,
  pub docs: Cow<'static, str>,
  pub deprecated: Option<Deprecated>,
  /// Arguments the page sends, named in camel case as Tauri reads them.
  pub parameters: Vec<CommandParameter>,
  /// TypeScript type the command resolves to.
  pub returns: String,
  /// Whether it takes or returns a Tauri `Channel`, which its module must import.
  pub uses_channel: bool,
}

impl SpectaCommand {
  /// Name of Tauri's `Channel` among the collected types.
  const CHANNEL: &'static str = "TAURI_CHANNEL";

  /// Name of the `Result` a command returns; a wrapper resolves to its success type and rejects on error.
  const RESULT: &'static str = "Result";
  const RESULT_MODULES: [&'static str; 2] = ["std::result", "core::result"];

  /// Reads the command `function` describes.
  ///
  /// # Errors
  ///
  /// Returns an error when Specta cannot render one of its types.
  pub(crate) fn read(function: &Function, exporter: &FrameworkExporter<'_>) -> Result<Self, Error> {
    let returned: Option<&DataType> = function
      .result()
      .map(|result| Self::get_success(result, exporter.types));
    let uses_channel: bool = function
      .args()
      .iter()
      .map(|(_, data_type)| data_type)
      .chain(returned)
      .any(|data_type| Self::find_channel(data_type, exporter.types).is_some());

    Ok(Self {
      name: function.name().to_string(),
      docs: function.docs.clone(),
      deprecated: function.deprecated.clone(),
      parameters: function
        .args()
        .iter()
        .map(|(name, data_type)| {
          Ok(CommandParameter {
            name: format_camel_case(name),
            type_name: Self::render_type(data_type, exporter)?,
          })
        })
        .collect::<Result<Vec<CommandParameter>, Error>>()?,
      returns: match returned {
        Some(data_type) => Self::render_type(data_type, exporter)?,
        None => String::from("void"),
      },
      uses_channel,
    })
  }

  /// Renders a type for a wrapper: Tauri's channel as `Channel<Payload>`, and any other type as Specta references it,
  /// with unnamed types inlined.
  fn render_type(data_type: &DataType, exporter: &FrameworkExporter<'_>) -> Result<String, Error> {
    let text: String = match Self::find_channel(data_type, exporter.types).map(|channel| &channel.inner) {
      None => exporter.reference(data_type)?,
      Some(NamedReferenceType::Reference { generics, .. }) if let Some((_, payload)) = generics.first() => {
        format!("Channel<{}>", exporter.reference(payload)?)
      }
      Some(_) => String::from("Channel<never>"),
    };

    Ok(TypeScriptSyntax::normalize_doc_indentation(&text))
  }

  /// Returns the reference to Tauri's channel, or `None` for another type.
  fn find_channel<'a>(data_type: &'a DataType, types: &Types) -> Option<&'a NamedReference> {
    let DataType::Reference(Reference::Named(reference)) = data_type else {
      return None;
    };
    let named = types.get(reference)?;

    (named.name == Self::CHANNEL && named.module_path.starts_with("tauri::")).then_some(reference)
  }

  /// Returns the success type of a `Result`, or `data_type` itself when it is not one.
  fn get_success<'a>(data_type: &'a DataType, types: &Types) -> &'a DataType {
    if let DataType::Reference(Reference::Named(reference)) = data_type
      && let Some(named) = types.get(reference)
      && named.name == Self::RESULT
      && Self::RESULT_MODULES.contains(&named.module_path.as_ref())
      && let NamedReferenceType::Reference { generics, .. } = &reference.inner
      && let [(_, success), _, ..] = generics.as_slice()
    {
      return success;
    }

    data_type
  }
}
