use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_enum_derive::EnumDisplay;
use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

/// Language of a translation, serialized as its code; `all` means every language.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, EnumDisplay, Serialize, Deserialize)]
pub enum TranslationLanguage {
  #[display("all")]
  #[serde(rename = "all")]
  All,
  #[display("eng")]
  #[serde(rename = "eng")]
  English,
  #[display("rus")]
  #[serde(rename = "rus")]
  Russian,
  #[display("ukr")]
  #[serde(rename = "ukr")]
  Ukrainian,
  #[display("pol")]
  #[serde(rename = "pol")]
  Polish,
  #[display("fra")]
  #[serde(rename = "fra")]
  French,
  #[display("ger")]
  #[serde(rename = "ger")]
  German,
  #[display("ita")]
  #[serde(rename = "ita")]
  Italian,
  #[display("spa")]
  #[serde(rename = "spa")]
  Spanish,
}

impl FromStr for TranslationLanguage {
  type Err = String;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "all" => Ok(Self::All),
      "eng" => Ok(Self::English),
      "rus" => Ok(Self::Russian),
      "ukr" => Ok(Self::Ukrainian),
      "pol" => Ok(Self::Polish),
      "fra" => Ok(Self::French),
      "ger" => Ok(Self::German),
      "ita" => Ok(Self::Italian),
      "spa" => Ok(Self::Spanish),
      _ => Err(format!("Unknown language: {s}")),
    }
  }
}

impl TranslationLanguage {
  /// Every single language, in code order.
  pub const LANGUAGES: [Self; 8] = [
    Self::English,
    Self::French,
    Self::German,
    Self::Italian,
    Self::Polish,
    Self::Russian,
    Self::Spanish,
    Self::Ukrainian,
  ];

  /// Returns every single language for [`Self::All`], or the language itself.
  pub fn expand(self) -> Vec<Self> {
    match self {
      Self::All => Self::LANGUAGES.to_vec(),
      language => vec![language],
    }
  }

  /// Returns the code page of this language's string tables, which is the one the game draws it in.
  ///
  /// The engine never decodes a table: `CStringTable` keeps its bytes, and the font maps each byte to a glyph. The
  /// language picks the font by a prefix (`CStringTable::SetLanguage`, `CGameFont::Initialize`): `_west`, Windows-1252,
  /// for French, German, Italian and Spanish; `_cent`, Windows-1250, for Polish; and no prefix, Windows-1251, for
  /// English, Russian and Ukrainian, as in the stock `localization.ltx` files.
  ///
  /// A table's own `encoding` declaration has no effect, and shipped tables contradict it: Clear Sky's Polish, Czech,
  /// Hungarian and German tables all declare Windows-1251. [`Self::All`] gives Windows-1251.
  pub fn get_encoding(self) -> XrayEncoding {
    match self {
      Self::French | Self::German | Self::Italian | Self::Spanish => XrayEncoding::WINDOWS_1252,
      Self::Polish => XrayEncoding::WINDOWS_1250,
      Self::All | Self::English | Self::Russian | Self::Ukrainian => XrayEncoding::WINDOWS_1251,
    }
  }

  /// Returns the label of [`Self::get_encoding`], as a string table declares it.
  pub const fn get_encoding_label(self) -> &'static str {
    match self {
      Self::French | Self::German | Self::Italian | Self::Spanish => "windows-1252",
      Self::Polish => "windows-1250",
      Self::All | Self::English | Self::Russian | Self::Ukrainian => "windows-1251",
    }
  }

  /// Returns the single language of a code.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an unknown code and for `all`.
  pub fn from_str_single(language: &str) -> XrfResult<Self> {
    Self::from_str(language).map_err(XrfError::invalid)?.into_single()
  }

  /// Returns this language when it is a single one.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for [`Self::All`].
  pub fn into_single(self) -> XrfResult<Self> {
    match self {
      Self::All => Err(XrfError::invalid(String::from("Unexpected language 'all' provided"))),
      language => Ok(language),
    }
  }

  /// Returns the language of a gamedata directory, such as the `rus` of `text/rus/st_dialogs.xml`.
  pub(crate) fn from_directory_name(directory_name: &str) -> Option<Self> {
    Self::from_str_single(directory_name).ok()
  }
}
