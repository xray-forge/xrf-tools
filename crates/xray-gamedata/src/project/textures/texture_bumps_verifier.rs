use std::sync::Arc;

use xray_thm::{ThmFile, ThmTrailingBytes};
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_material::{XrayMaterialBumpInput, XrayMaterialDeclaration, XrayMaterialDescriptor};
use xrf_material_xray_import::XrayMaterialResolver;
use xrf_report::Finding;
use xrf_vfs::{XrayAsset, XrayAssetType as AssetType, XrayResolution, XraySearch};

use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::textures::texture_bump_verdict::TextureBumpVerdict;
use crate::project::textures::texture_bump_verification::TextureBumpVerification;
use crate::project::textures::texture_bumps_verification_result::GamedataTextureBumpsVerificationResult;

/// Verifies that every bump a texture descriptor asks for is the one the engine binds.
///
/// Every `.thm` is read, with or without a texture beside it, as in `CTextureDescrMngr::LoadTHM`, and resolved by
/// [`XrayMaterialResolver`] under the engine's rules:
///
/// - The texture type decides whether the engine uses the file at all.
/// - The bump name is taken as written, without a `_bump` convention, and the `#` companion is derived from it.
/// - `texture_load` substitutes a dummy for a missing name containing `_bump`.
/// - A missing bump does not turn bump mapping off, because `bump_exist` only tests that the name is not empty. The
///   surface is flat but still pays for the bump shader, and the log says `! Fallback to default bump map`.
///
/// Findings are split by their fix: `textures.bump` needs the bump file, `textures.bump-companion` its `#` file, and
/// `textures.bump-declaration` a changed descriptor, since the engine never reads what it declares. A missing companion
/// is a warning: the engine binds `ed\ed_dummy_bump#`, whose flat alpha removes parallax and whose constant error term
/// leaves the DXT normal uncorrected, but the surface is still bumped. Vanilla ships one such pair.
///
/// `textures.chunk-residue` warns of bytes past a chunk's fields, which the engine does not read.
pub(crate) struct TextureBumpsVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
}

impl<'a> TextureBumpsVerifier<'a> {
  pub(crate) fn new(project: &'a GamedataProject, options: &'a GamedataProjectVerifyOptions) -> Self {
    Self { options, project }
  }

  pub(crate) fn verify(&self) -> GamedataTextureBumpsVerificationResult {
    let descriptors: Vec<XrayAsset> = self.project.entries_of_type(AssetType::Thm);
    let search: &XraySearch = self.project.search();

    let verifications: Vec<TextureBumpVerification> = descriptors
      .par_iter()
      .filter(|_| !self.options.job.is_cancelled())
      .map(|descriptor| {
        let path: &str = descriptor.get_logical_path().as_str();

        let file: XrfResult<Arc<ThmFile>> = XrayMaterialResolver::read_descriptor(search, descriptor);
        let verification: TextureBumpVerification = Self::verify_descriptor(
          path,
          &XrayMaterialResolver::describe_read_descriptor(search, descriptor, &file),
        );

        match &file {
          Ok(file) if !file.trailing.is_empty() => {
            verification.with_trailing_bytes(Self::describe_trailing(path, &file.trailing))
          }
          _ => verification,
        }
      })
      .collect();

    let mut result: GamedataTextureBumpsVerificationResult = GamedataTextureBumpsVerificationResult::default();

    for verification in verifications {
      if self.options.job.is_cancelled() {
        break;
      }

      match verification.verdict {
        TextureBumpVerdict::Undeclared => {}
        TextureBumpVerdict::Bound {
          is_bump_missing,
          is_companion_missing,
        } => {
          result.checked_bumps_count += 1;
          result.unresolved_bumps_count += u32::from(is_bump_missing);
          result.missing_companions_count += u32::from(is_companion_missing);
        }
        TextureBumpVerdict::InvalidDeclaration => result.invalid_bump_declarations_count += 1,
      }

      result.trailing_descriptors_count += u32::from(verification.has_trailing_bytes);
      result.findings.extend(verification.findings);
    }

    result
      .findings
      .sort_by(GamedataFindingFactory::cmp_by_asset_path_rule_and_message);

    result
  }

  /// Verifies the material of one descriptor.
  fn verify_descriptor(path: &str, material: &XrayMaterialDescriptor) -> TextureBumpVerification {
    match &material.declaration {
      XrayMaterialDeclaration::NoDescriptor
      | XrayMaterialDeclaration::NoBumpChunk
      | XrayMaterialDeclaration::Disabled { .. } => TextureBumpVerification::undeclared(),
      XrayMaterialDeclaration::Unreadable { reason } => {
        // A failure, not a descriptor that declares no bump.

        TextureBumpVerification::undeclared().with_finding(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::TexturesRead,
          path,
          format!("Texture descriptor is not readable: {reason}"),
        ))
      }
      XrayMaterialDeclaration::TypeDisqualified {
        label,
        declared_bump: Some(bump_name),
        ..
      } => TextureBumpVerification::invalid().with_finding(GamedataFindingFactory::warning_for_asset(
        GamedataVerificationRule::TexturesBumpDeclaration,
        path,
        format!(
          "Texture descriptor declares bump '{bump_name}' but its texture type '{label}' is skipped by the engine"
        ),
      )),
      XrayMaterialDeclaration::TypeDisqualified { .. } => TextureBumpVerification::undeclared(),
      XrayMaterialDeclaration::EmptyName { mode } => {
        TextureBumpVerification::invalid().with_finding(GamedataFindingFactory::warning_for_asset(
          GamedataVerificationRule::TexturesBumpDeclaration,
          path,
          format!("Texture descriptor asks for a bump in mode '{mode:?}' with an empty name"),
        ))
      }
      XrayMaterialDeclaration::Declared { name, .. } => {
        let Some(bump) = &material.bump else {
          return TextureBumpVerification::undeclared();
        };

        // A missing bump is one finding: its companion is missing too, and generating the pair fixes both.
        let is_bump_missing: bool = !bump.bump.is_declared_file();
        let is_companion_missing: bool = !is_bump_missing && !bump.companion.is_declared_file();
        let mut verification: TextureBumpVerification = TextureBumpVerification::of(TextureBumpVerdict::Bound {
          is_bump_missing,
          is_companion_missing,
        });

        if let Some(bound) = Self::describe_substitution(&bump.bump) {
          return verification.with_finding(GamedataFindingFactory::for_asset(
            GamedataVerificationRule::TexturesBump,
            path,
            format!("Texture descriptor declares bump '{name}' that is not in gamedata, the engine binds {bound}"),
          ));
        }

        if let Some(bound) = Self::describe_substitution(&bump.companion) {
          verification = verification.with_finding(GamedataFindingFactory::warning_for_asset(
            GamedataVerificationRule::TexturesBumpCompanion,
            path,
            format!(
              "Texture descriptor declares bump '{name}' whose companion '{}' is not in gamedata, the engine binds {bound}",
              bump.companion.reference
            ),
          ));
        }

        verification
      }
    }
  }

  /// Creates the warning for bytes past the chunks' fields, with their count and the chunks they follow.
  fn describe_trailing(path: &str, trailing: &[ThmTrailingBytes]) -> Finding {
    let ignored: usize = trailing.iter().map(|trailing| trailing.data.len()).sum();
    let chunks: String = trailing
      .iter()
      .map(|trailing| format!("0x{:04X}", trailing.id))
      .collect::<Vec<_>>()
      .join(", ");
    let bytes: &str = if ignored == 1 { "byte" } else { "bytes" };

    GamedataFindingFactory::warning_for_asset(
      GamedataVerificationRule::TexturesChunkResidue,
      path,
      format!(
        "Texture descriptor carries {ignored} {bytes} the engine never reads, past the fields of chunks {chunks}"
      ),
    )
  }

  /// Describes the texture the renderer binds instead of a missing input; `None` for one that resolved.
  fn describe_substitution(input: &XrayMaterialBumpInput) -> Option<String> {
    match &input.resolution {
      XrayResolution::Resolved { .. } => None,
      XrayResolution::Substituted { fallback, .. } => Some(format!("'{fallback}'")),
      XrayResolution::Missing { .. } | XrayResolution::NoScope | XrayResolution::Rejected { .. } => {
        Some(String::from("nothing"))
      }
    }
  }
}
