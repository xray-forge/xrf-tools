use std::borrow::Cow;

use specta::Types;
use specta::datatype::{DataType, Deprecated, Function, NamedReference, NamedReferenceType, Reference};
use specta_typescript::{Error, FrameworkExporter};
use xrf_text::format_camel_case;

use crate::collected::CommandParameter;
use crate::typescript::TypeScriptSyntax;

/// One typed command as its builder registered it, its types rendered through Specta's exporter.
#[derive(Clone, Debug)]
pub(crate) struct SpectaCommand {
  /// The command's wire name (`open_level`), its `#[tauri::command(rename)]`, which Tauri Specta gives the function.
  pub name: String,
  pub docs: Cow<'static, str>,
  pub deprecated: Option<Deprecated>,
  /// The page-sent arguments, named in camel case as Tauri reads them from the payload.
  pub parameters: Vec<CommandParameter>,
  /// What the command resolves to.
  pub returns: String,
  /// Whether it takes or answers a Tauri `Channel`, which its module then imports.
  pub uses_channel: bool,
}

impl SpectaCommand {
  /// The name Tauri gives its `Channel` among the collected types.
  const CHANNEL: &'static str = "TAURI_CHANNEL";

  /// The name and module of the `Result` a command answers, whose success alone a throwing wrapper resolves to.
  const RESULT: &'static str = "Result";
  const RESULT_MODULES: [&'static str; 2] = ["std::result", "core::result"];

  /// Reads the command `function` describes.
  ///
  /// # Errors
  ///
  /// When Specta cannot render one of its types.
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

  /// A type as a wrapper spells it: Tauri's channel as `Channel<Payload>`, anything else as Specta references it,
  /// which inlines a type without a name.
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

  /// The reference `data_type` makes to Tauri's channel, where it is one.
  fn find_channel<'a>(data_type: &'a DataType, types: &Types) -> Option<&'a NamedReference> {
    let DataType::Reference(Reference::Named(reference)) = data_type else {
      return None;
    };
    let named = types.get(reference)?;

    (named.name == Self::CHANNEL && named.module_path.starts_with("tauri::")).then_some(reference)
  }

  /// What a command resolves to when it answers a `Result`, which a throwing wrapper rejects on error; the answer
  /// itself otherwise.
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
