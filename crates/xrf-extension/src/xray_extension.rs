use std::fmt::{Display, Formatter, Result as FmtResult};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::file_extension::{get_file_extension, get_path_extension};

/// Declares the extensions once, for the enum, its serialized names and its parser.
macro_rules! declare_xray_extensions {
  ($($(#[$attribute:meta])* $variant:ident => $spelling:literal,)+) => {
    /// File extension that X-Ray game data or XRF tooling ships, one variant per spelling on disk.
    ///
    /// Each serialized name is the exact spelling, such as `ps_static`, which a case convention would change.
    #[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
    #[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
    pub enum XrayExtension {
      $(
        $(#[$attribute])*
        #[serde(rename = $spelling)]
        $variant,
      )+
    }

    impl XrayExtension {
      /// Every extension, in declaration order.
      pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

      /// Length of the longest spelling, which sizes the buffer of [`Self::parse`].
      const LONGEST_SPELLING: usize = {
        let spellings: &[&str] = &[$($spelling,)+];
        let mut longest: usize = 0;
        let mut index: usize = 0;

        while index < spellings.len() {
          if spellings[index].len() > longest {
            longest = spellings[index].len();
          }

          index += 1;
        }

        longest
      };

      /// Returns the spelling on disk, which is also the serialized name.
      pub const fn as_str(self) -> &'static str {
        match self {
          $(Self::$variant => $spelling,)+
        }
      }

      /// Parses an extension without its dot, ignoring case; `None` for one not declared here.
      ///
      /// Allocates nothing, since it runs for every entry of large name tables.
      pub fn parse(value: &str) -> Option<Self> {
        let bytes: &[u8] = value.as_bytes();

        if bytes.len() > Self::LONGEST_SPELLING {
          return None;
        }

        let mut folded: [u8; Self::LONGEST_SPELLING] = [0; Self::LONGEST_SPELLING];

        folded[..bytes.len()].copy_from_slice(bytes);
        folded[..bytes.len()].make_ascii_lowercase();

        // Never fails: ASCII folding of text keeps it valid UTF-8.
        match std::str::from_utf8(&folded[..bytes.len()]).ok()? {
          $($spelling => Some(Self::$variant),)+
          _ => None,
        }
      }
    }
  };
}

declare_xray_extensions! {
  Ai => "ai",
  Anm => "anm",
  Anm1 => "anm1",
  Bat => "bat",
  Bmp => "bmp",
  CForm => "cform",
  Cmd => "cmd",
  Cs => "cs",
  Dds => "dds",
  Details => "details",
  Dm => "dm",
  Ds => "ds",
  Efd => "efd",
  EnvMod => "env_mod",
  Flac => "flac",
  FogVol => "fog_vol",
  Game => "game",
  Geom => "geom",
  GeomX => "geomx",
  Gs => "gs",
  H => "h",
  /// D3D11 shader source, which some trees ship loose in `shaders\d3d11\` beside the older `.ps` and `.vs` pairs.
  Hlsl => "hlsl",
  Hom => "hom",
  Hs => "hs",
  Htm => "htm",
  Html => "html",
  Ini => "ini",
  /// Second spelling of `jpg`; both are read, since a picture's decoder is picked by its extension.
  Jpeg => "jpeg",
  Jpg => "jpg",
  Json => "json",
  Lights => "lights",
  Log => "log",
  Ltx => "ltx",
  Lua => "lua",
  Md => "md",
  /// Editable object of the SDK, the source of an OGF; `xray-object-rawdata` compiles and decompiles it.
  Object => "object",
  Ogf => "ogf",
  Ogg => "ogg",
  Ogm => "ogm",
  Omf => "omf",
  Png => "png",
  Ppe => "ppe",
  Ps => "ps",
  PsStatic => "ps_static",
  Py => "py",
  S => "s",
  /// Shader source beside `s` in a shaders tree; the trailing underscore is part of the spelling.
  S_ => "s_",
  Script => "script",
  Seq => "seq",
  /// File beside `seq` in the same trees, with the trailing underscore of `s_`.
  Seq_ => "seq_",
  SndStatic => "snd_static",
  /// Sound occlusion mesh of a level, beside `hom`.
  Som => "som",
  Spawn => "spawn",
  Tga => "tga",
  Thm => "thm",
  /// XRF source of a generated config. `xrf-ltx` looks for it beside an absent `.ltx` to tell an unbuilt config from a
  /// missing one.
  Ts => "ts",
  /// Plain notes, which vanilla ships beside its configs.
  Txt => "txt",
  Vs => "vs",
  Wallmarks => "wallmarks",
  Wav => "wav",
  Xml => "xml",
  /// Shader library container, used only by `shaders.xr`.
  Xr => "xr",
}

impl XrayExtension {
  /// Returns the media type a webview needs to show or play the file as is, or `None` when it cannot.
  pub const fn get_media_type(self) -> Option<&'static str> {
    match self {
      Self::Bmp => Some("image/bmp"),
      Self::Jpeg | Self::Jpg => Some("image/jpeg"),
      Self::Png => Some("image/png"),
      Self::Flac => Some("audio/flac"),
      Self::Ogg => Some("audio/ogg"),
      Self::Wav => Some("audio/wav"),
      _ => None,
    }
  }

  /// Returns whether `name` has this extension, ignoring ASCII case.
  pub fn matches(self, name: &str) -> bool {
    self.is_spelled_by(get_file_extension(name))
  }

  /// Returns whether the file name of `path` has this extension, ignoring ASCII case.
  pub fn matches_path(self, path: &Path) -> bool {
    self.is_spelled_by(get_path_extension(path))
  }

  /// Returns whether an extension split off a name is this one, in any case.
  fn is_spelled_by(self, extension: Option<&str>) -> bool {
    extension.is_some_and(|extension| extension.eq_ignore_ascii_case(self.as_str()))
  }
}

impl Display for XrayExtension {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    formatter.write_str(self.as_str())
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_collections::HashSet;
  use xrf_testing::HostFilesystem;

  use super::XrayExtension;

  #[test]
  fn reads_an_extension_off_its_spelling() {
    assert_eq!(XrayExtension::parse("ltx"), Some(XrayExtension::Ltx));
    assert_eq!(XrayExtension::parse("ps_static"), Some(XrayExtension::PsStatic));
    assert_eq!(XrayExtension::parse("snd_static"), Some(XrayExtension::SndStatic));
    assert_eq!(XrayExtension::parse("geomx"), Some(XrayExtension::GeomX));
    assert_eq!(XrayExtension::parse("cform"), Some(XrayExtension::CForm));
  }

  #[test]
  fn tells_apart_the_spellings_a_normalizing_vocabulary_would_merge() {
    assert_ne!(XrayExtension::parse("anm"), XrayExtension::parse("anm1"));
    assert_ne!(XrayExtension::parse("s"), XrayExtension::parse("s_"));
    assert_ne!(XrayExtension::parse("seq"), XrayExtension::parse("seq_"));
    assert_ne!(XrayExtension::parse("htm"), XrayExtension::parse("html"));
  }

  #[test]
  fn reads_a_spelling_whatever_case_it_was_authored_in() {
    assert_eq!(XrayExtension::parse("DDS"), Some(XrayExtension::Dds));
    assert_eq!(XrayExtension::parse("Ltx"), Some(XrayExtension::Ltx));
    assert_eq!(XrayExtension::parse("PS_STATIC"), Some(XrayExtension::PsStatic));
  }

  #[test]
  fn reads_nothing_off_a_spelling_the_vocabulary_does_not_hold() {
    assert_eq!(XrayExtension::parse("psd"), None);
    assert_eq!(XrayExtension::parse(""), None);
    // Longer than any spelling, so it takes the early exit.
    assert_eq!(XrayExtension::parse("ltx_but_much_longer"), None);
  }

  #[test]
  fn reads_nothing_off_a_dotted_spelling() {
    assert_eq!(XrayExtension::parse(".ltx"), None);
    assert_eq!(XrayExtension::parse("system.ltx"), None);
  }

  #[test]
  fn survives_a_spelling_that_is_not_ascii() {
    assert_eq!(XrayExtension::parse("ltx\u{00e9}"), None);
    assert_eq!(XrayExtension::parse("\u{0424}"), None);
  }

  #[test]
  fn every_declared_spelling_parses_back_to_the_variant_that_declared_it() {
    for extension in XrayExtension::ALL {
      assert_eq!(
        XrayExtension::parse(extension.as_str()),
        Some(*extension),
        "{extension} does not parse back to itself"
      );
      assert_eq!(
        XrayExtension::parse(&extension.as_str().to_uppercase()),
        Some(*extension),
        "{extension} does not parse back to itself in upper case"
      );
    }
  }

  #[test]
  fn no_two_variants_claim_one_spelling() {
    let mut seen: HashSet<&str> = HashSet::new();

    for extension in XrayExtension::ALL {
      assert!(seen.insert(extension.as_str()), "{extension} is declared twice");
    }

    assert_eq!(seen.len(), XrayExtension::ALL.len());
  }

  #[test]
  fn the_vocabulary_holds_every_spelling_it_held_before() {
    // Pins the count, since nothing else fails when a variant is removed.
    assert_eq!(XrayExtension::ALL.len(), 62);
  }

  #[test]
  fn only_the_spellings_a_webview_handles_name_a_media_type() {
    for (extension, expected) in [
      (XrayExtension::Png, Some("image/png")),
      (XrayExtension::Jpg, Some("image/jpeg")),
      (XrayExtension::Jpeg, Some("image/jpeg")),
      (XrayExtension::Bmp, Some("image/bmp")),
      (XrayExtension::Flac, Some("audio/flac")),
      (XrayExtension::Ogg, Some("audio/ogg")),
      (XrayExtension::Wav, Some("audio/wav")),
    ] {
      assert_eq!(
        extension.get_media_type(),
        expected,
        "{extension} is handed over as it stands"
      );
    }
  }

  #[test]
  fn a_picture_no_browser_renders_names_no_media_type() {
    // Pictures that no browser displays.
    for extension in [XrayExtension::Dds, XrayExtension::Tga] {
      assert_eq!(
        extension.get_media_type(),
        None,
        "{extension} needs a transcode, not a media type"
      );
    }
  }

  #[test]
  fn the_spellings_are_declared_in_alphabetical_order() {
    // Declaration order is also the order of `ALL` and of the generated TypeScript enum.
    let spellings: Vec<&str> = XrayExtension::ALL.iter().map(|extension| extension.as_str()).collect();
    let mut sorted: Vec<&str> = spellings.clone();

    sorted.sort_unstable();

    assert_eq!(spellings, sorted);
  }

  #[test]
  fn an_archive_volume_spelling_is_not_a_member() {
    for spelling in ["db", "db0", "db9", "xdb", "xdb0", "xdb9", "xrfdb", "xrfdb0"] {
      assert_eq!(XrayExtension::parse(spelling), None, "{spelling} is not vocabulary");
    }
  }

  #[test]
  fn every_spelling_is_lower_case_and_undotted() {
    for extension in XrayExtension::ALL {
      let spelling: &str = extension.as_str();

      assert!(!spelling.is_empty(), "a spelling cannot be empty");
      assert!(
        spelling.chars().all(|character| !character.is_ascii_uppercase()),
        "{spelling} has to be declared folded, because that is what `parse` compares against"
      );
      assert!(!spelling.contains('.'), "{spelling} is an extension, not a suffix");
    }
  }

  #[test]
  fn serializes_as_the_spelling_on_disk_rather_than_as_the_variant() {
    // A case convention would give `psStatic` here.
    assert_eq!(
      serde_json::to_string(&XrayExtension::PsStatic).expect("serializes"),
      "\"ps_static\""
    );
    assert_eq!(
      serde_json::from_str::<XrayExtension>("\"snd_static\"").expect("deserializes"),
      XrayExtension::SndStatic
    );

    for extension in XrayExtension::ALL {
      assert_eq!(
        serde_json::to_string(extension).expect("serializes"),
        format!("\"{}\"", extension.as_str())
      );
    }
  }

  #[test]
  fn answers_whether_a_name_carries_this_extension() {
    assert!(XrayExtension::Ltx.matches("configs\\system.ltx"));
    assert!(XrayExtension::Ltx.matches("configs\\SYSTEM.LTX"));
    assert!(XrayExtension::S.matches("shaders\\r1\\.s"));

    assert!(!XrayExtension::Ltx.matches("configs\\system.xml"));
    assert!(!XrayExtension::Xml.matches("notes.myxml"));
    assert!(!XrayExtension::Xml.matches("xml"));
    assert!(!XrayExtension::Ltx.matches("configs\\myltx"));
    assert!(!XrayExtension::Ltx.matches("readme."));
    assert!(!XrayExtension::Ltx.matches("system"));
  }

  #[test]
  fn answers_whether_a_path_carries_this_extension() {
    assert!(XrayExtension::Ltx.matches_path(Path::new("configs/system.ltx")));
    assert!(XrayExtension::Ltx.matches_path(Path::new("configs/SYSTEM.LTX")));
    assert!(XrayExtension::S.matches_path(Path::new("shaders/r1/.s")));

    assert!(!XrayExtension::Ltx.matches_path(Path::new("configs/system.xml")));
    assert!(!XrayExtension::Json.matches_path(Path::new("out.json/pack")));
  }

  #[test]
  fn matches_a_path_whose_parent_directory_is_not_valid_text() {
    // Converting the whole path with `to_str` fails here, though the file name is valid text.
    let path: PathBuf = PathBuf::from(HostFilesystem::non_unicode_file_name()).join("ak74.png");

    assert!(path.to_str().is_none(), "the whole path has to be unreadable as text");
    assert!(XrayExtension::Png.matches_path(&path));
    assert!(!XrayExtension::Dds.matches_path(&path));
  }

  #[test]
  fn matching_a_name_agrees_with_reading_its_extension() {
    for name in ["configs\\system.ltx", "TEXTURES\\A.DDS", ".s", "notes.myxml", "level"] {
      for extension in XrayExtension::ALL {
        assert_eq!(
          extension.matches(name),
          crate::xray_extension_of::XrayExtensionOf::of(name).known() == Some(*extension),
          "{extension} disagrees with itself about '{name}'"
        );
      }
    }
  }

  #[test]
  fn renders_as_the_spelling_it_is_written_with() {
    assert_eq!(XrayExtension::EnvMod.to_string(), "env_mod");
    assert_eq!(format!("{}", XrayExtension::Xr), "xr");
  }
}
