use serde::Serialize;
use xrf_editor_core::TauriResult;
use xrf_vfs::{XrayAsset, XrayAssetRules, XrayAssetType, XrayLogicalPath, XraySearch};

use crate::edit::{
  TextureDescriptorForm, TextureReferenceField, TextureReferenceRename, TextureSaveAsBump, TextureSaveAsFile,
  TextureSaveAsRole, TextureSaveAsTarget,
};

/// Files a Save as writes, and the descriptor fields it renames.
///
/// The dialog and the save both build this plan, so the user confirms exactly what is written.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureSaveAsPlan {
  /// Normalized texture name of the copy.
  pub destination: String,
  /// Whether the original has its own bump map files, so the bump choice matters.
  pub has_bump_pair: bool,
  /// Files to write, in write order: the texture and descriptor always, the bump map files only when copied.
  pub files: Vec<TextureSaveAsFile>,
  /// Descriptor fields changed to name the copy's files; empty when the bump map is shared.
  pub renames: Vec<TextureReferenceRename>,
}

impl TextureSaveAsPlan {
  /// Plans a copy of a texture of the roots under its destination name.
  ///
  /// # Errors
  ///
  /// Returns an error when either name is invalid, both names are the same, or the texture is missing or archived.
  pub(crate) fn build(
    search: &XraySearch,
    target: &TextureSaveAsTarget,
    form: &TextureDescriptorForm,
    bump: TextureSaveAsBump,
  ) -> TauriResult<Self> {
    let reference: String = Self::normalize(&target.reference)?;
    let destination: String = Self::normalize(&target.destination)?;

    if destination == reference {
      return Err(format!(
        "'{reference}' is the original's name; choose another name for the copy, or use Save"
      ));
    }

    let texture: XrayAsset = Self::find(search, TextureSaveAsRole::Texture, &reference)?
      .ok_or_else(|| format!("No texture named '{reference}' was found in the open roots"))?;

    if texture.to_physical_path().is_none() {
      return Err(format!(
        "'{reference}' is served out of an archive, so there is no file to copy; extract it first"
      ));
    }

    Ok(Self {
      has_bump_pair: Self::find(search, TextureSaveAsRole::Bump, &reference)?.is_some(),
      files: Self::plan_files(search, &reference, &destination, bump)?,
      renames: match bump {
        TextureSaveAsBump::Own => Self::plan_renames(form, &reference, &destination),
        TextureSaveAsBump::Shared => Vec::new(),
      },
      destination,
    })
  }

  /// Lists the existing files to copy, plus the descriptor even when missing; bump map files only when owned.
  fn plan_files(
    search: &XraySearch,
    reference: &str,
    destination: &str,
    bump: TextureSaveAsBump,
  ) -> TauriResult<Vec<TextureSaveAsFile>> {
    let mut files: Vec<TextureSaveAsFile> = Vec::with_capacity(TextureSaveAsRole::ALL.len());

    for role in TextureSaveAsRole::ALL {
      if role.is_bump() && bump == TextureSaveAsBump::Shared {
        continue;
      }

      let from: Option<XrayAsset> = Self::find(search, role, reference)?;

      // A missing descriptor is created from the form; a missing bump file is skipped.
      if from.is_none() && role != TextureSaveAsRole::Descriptor {
        continue;
      }

      let to: String = Self::logical_path(role, destination)?;

      files.push(TextureSaveAsFile {
        role,
        from: from.map(|asset| asset.get_logical_path().as_str().to_owned()),
        is_replacing: search.find(&to)?.is_some(),
        to,
      });
    }

    Ok(files)
  }

  /// Lists the form's fields that name the original texture or its bump pair.
  fn plan_renames(form: &TextureDescriptorForm, reference: &str, destination: &str) -> Vec<TextureReferenceRename> {
    let owned: [(String, String); 3] = [
      TextureSaveAsRole::Texture,
      TextureSaveAsRole::Bump,
      TextureSaveAsRole::Companion,
    ]
    .map(|role| (role.name_for(reference), role.name_for(destination)));

    [
      (TextureReferenceField::Bump, &form.bump_name),
      (TextureReferenceField::Detail, &form.detail_name),
    ]
    .into_iter()
    .filter_map(|(field, value)| {
      // An empty or invalid name matches none of the texture's files.
      let named: String = XrayLogicalPath::normalize(value).ok()?;
      let (_, to) = owned.iter().find(|(from, _)| *from == named)?;

      Some(TextureReferenceRename {
        field,
        from: value.clone(),
        to: to.clone(),
      })
    })
    .collect()
  }

  /// Normalizes a texture name as the engine reads it: lowercase, with backslashes and without `.dds`.
  fn normalize(reference: &str) -> TauriResult<String> {
    let rules: XrayAssetRules = Self::rules_of(XrayAssetType::Dds)?;
    let path: XrayLogicalPath = rules
      .locate(reference)
      .map_err(|error| format!("'{reference}' is not a valid texture name: {error}"))?;

    rules
      .to_reference(&path)
      .ok_or_else(|| format!("'{reference}' is not a valid texture name"))
  }

  /// Finds the file of `role` for `texture` in the roots.
  fn find(search: &XraySearch, role: TextureSaveAsRole, texture: &str) -> TauriResult<Option<XrayAsset>> {
    search.find(&Self::logical_path(role, texture)?).map_err(String::from)
  }

  /// Returns the logical path of the file of `role` for `texture`.
  fn logical_path(role: TextureSaveAsRole, texture: &str) -> TauriResult<String> {
    Ok(
      Self::rules_of(role.get_asset_type())?
        .locate(&role.name_for(texture))?
        .as_str()
        .to_owned(),
    )
  }

  fn rules_of(asset_type: XrayAssetType) -> TauriResult<XrayAssetRules> {
    asset_type
      .get_rules()
      .ok_or_else(|| format!("{asset_type:?} files have no directory in the roots"))
  }
}
