//! Packs every visual under a path and reports its defects.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xray_ogf::OgfFile;
use xrf_cli_core::host_walk::HostWalk;
use xrf_error::XrfError;
use xrf_extension::XrayExtension;
use xrf_fs::{format_path, format_portable_path};
use xrf_math::Vector3d;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_visual::{VisualBounds, VisualDescription, VisualPackage, VisualPacker, VisualSkipCause, VisualSubmesh};

use crate::verify::ogf_texture_resolver::OgfTextureResolver;
use crate::verify::ogf_verification_result::OgfVerificationResult;
use crate::verify::ogf_verification_stats::OgfVerificationStats;
use crate::verify::texture_resolution::TextureResolution;

/// Share of the declared bounding box's summed side lengths that geometry may exceed before it is reported.
///
/// Exporters pad declared bounds and floats carry error, so only a gross disagreement is worth reporting.
const BOUNDS_TOLERANCE_RATIO: f32 = 0.01;
const BOUNDS_TOLERANCE_FLOOR: f32 = 0.001;

pub(crate) struct OgfVerifier<'a> {
  root: &'a Path,
  /// Roots layered behind each visual's own tree, as the engine reads an overlay.
  roots: Vec<PathBuf>,
}

impl<'a> OgfVerifier<'a> {
  /// Largest deviation of a vertex's weight sum from one that counts as float error.
  const SKIN_WEIGHT_TOLERANCE: f32 = 1e-3;

  pub(crate) fn new(root: &'a Path, roots: Vec<PathBuf>) -> Self {
    Self { root, roots }
  }

  pub(crate) fn run(&self) -> OgfVerificationResult {
    let started_at: Instant = Instant::now();

    let mut stats: OgfVerificationStats = OgfVerificationStats::default();
    let mut read_findings: Vec<Finding> = Vec::new();
    let mut geometry_findings: Vec<Finding> = Vec::new();
    let mut bounds_findings: Vec<Finding> = Vec::new();
    let mut texture_findings: Vec<Finding> = Vec::new();
    let mut textures: OgfTextureResolver = OgfTextureResolver::new(self.roots.clone());

    // Files and directories that could not be read at all, unlike files that were read and judged malformed.
    let mut io_failures: usize = 0;

    for path in HostWalk::files_with(self.root, XrayExtension::Ogf) {
      // An unreadable directory is a read finding, because its visuals were never judged.
      let path: PathBuf = match path {
        Ok(path) => path,
        Err(error) => {
          stats.unreadable_files += 1;
          io_failures += 1;
          read_findings.push(Finding::failure(RuleId::of_static("ogf.read"), None, error.to_string()));

          continue;
        }
      };

      stats.files += 1;

      // A file the reader refuses is an error value here. A panic in the reader is a defect of the tool and aborts the
      // release build.
      let file: OgfFile = match OgfFile::read_from_path(&path) {
        Ok(file) => file,
        Err(error) => {
          stats.unreadable_files += 1;

          if matches!(error, XrfError::Io { .. }) {
            io_failures += 1;
          }

          read_findings.push(Finding::failure(
            RuleId::of_static("ogf.read"),
            Some(self.subject(&path)),
            error.to_string(),
          ));

          continue;
        }
      };

      self.count_source_formats(&mut stats, &file);

      let package: VisualPackage = VisualPacker::pack(&file);

      self.count_package(&mut stats, &package.description);
      Self::count_skin(&mut stats, &package);

      geometry_findings.extend(self.geometry_findings(&path, &package.description));

      if let Some(finding) = self.bounds_finding(&path, &package.description) {
        stats.bounds_disagreements += 1;
        bounds_findings.push(finding);
      }

      texture_findings.extend(self.texture_findings(&mut stats, &mut textures, &path, &package.description));

      if package.description.submeshes.iter().all(|it| it.geometry().is_none()) {
        stats.files_without_geometry += 1;
      }
    }

    // A refused file fails the check. A file or directory that could not be read makes it an error, which outranks
    // every verdict, because its visuals were never judged.
    let read_status: Status = if io_failures > 0 {
      Status::Error
    } else {
      Status::from_is_valid(read_findings.is_empty())
    };
    let geometry_status: Status = if stats.malformed_submeshes > 0 {
      Status::Failed
    } else if stats.unsupported_submeshes > 0 {
      Status::Incomplete
    } else {
      Status::Passed
    };
    let bounds_status: Status = match bounds_findings.is_empty() {
      true => Status::Passed,
      false => Status::Incomplete,
    };

    let texture_status: Status = if stats.unreadable_textures > 0 {
      Status::Failed
    } else if stats.missing_texture_references > 0 || stats.visuals_without_root > 0 {
      // The engine would draw its dummy texture, or the visual sits outside any root. Both are common in an overlay
      // tree, so the check is incomplete rather than failed.
      Status::Incomplete
    } else {
      Status::Passed
    };

    stats.distinct_textures = textures.distinct_textures();

    // A path without visuals judged nothing, so every check is skipped rather than passed.
    let [read_status, geometry_status, bounds_status, texture_status]: [Status; 4] =
      if stats.files == 0 && read_findings.is_empty() {
        [Status::Skipped; 4]
      } else {
        [read_status, geometry_status, bounds_status, texture_status]
      };

    let duration: Duration = started_at.elapsed();

    OgfVerificationResult {
      report: Report::new(vec![
        CheckReport::new(
          CheckId::of_static("ogf.read"),
          read_status,
          Some(duration),
          read_findings,
        ),
        CheckReport::new(
          CheckId::of_static("ogf.geometry"),
          geometry_status,
          Some(duration),
          geometry_findings,
        ),
        CheckReport::new(
          CheckId::of_static("ogf.bounds"),
          bounds_status,
          Some(duration),
          bounds_findings,
        ),
        CheckReport::new(
          CheckId::of_static("ogf.textures"),
          texture_status,
          Some(duration),
          texture_findings,
        ),
      ]),
      stats,
      duration,
    }
  }

  /// Counts the formats the file declares, before packing normalizes them.
  fn count_source_formats(&self, stats: &mut OgfVerificationStats, file: &OgfFile) {
    *stats.versions.entry(file.header.version).or_default() += 1;

    let sources: Vec<&OgfFile> = match file.children.as_ref().map(|it| it.nested.as_slice()) {
      Some(nested) if !nested.is_empty() => nested.iter().collect(),
      _ => vec![file],
    };

    for source in sources {
      let format: String = match source.geometry.as_ref().and_then(|it| it.vertex_format) {
        Some(format) => format!("{format:#010x}"),
        None => String::from("none"),
      };

      OgfVerificationStats::count(&mut stats.vertex_formats, format);
    }
  }

  fn count_package(&self, stats: &mut OgfVerificationStats, description: &VisualDescription) {
    OgfVerificationStats::count(&mut stats.root_model_types, description.model_type_label.clone());

    for submesh in &description.submeshes {
      stats.submeshes += 1;
      OgfVerificationStats::count(&mut stats.submesh_model_types, submesh.model_type_label.clone());

      match submesh.geometry() {
        Some(geometry) => {
          stats.packed_submeshes += 1;

          if submesh.is_progressive() {
            stats.progressive_submeshes += 1;

            if geometry.get_default_level().count < geometry.index_count {
              stats.progressive_submeshes_drawing_part_of_the_buffer += 1;
            }
          }
        }
        None => match submesh.skipped().map(|(cause, _)| cause) {
          Some(VisualSkipCause::Unsupported) => stats.unsupported_submeshes += 1,
          Some(VisualSkipCause::Malformed) => stats.malformed_submeshes += 1,
          None => {}
        },
      }
    }
  }

  /// Counts skinned submeshes and their vertices whose weights do not sum to one.
  fn count_skin(stats: &mut OgfVerificationStats, package: &VisualPackage) {
    for submesh in &package.description.submeshes {
      let Some(skin) = submesh.geometry().and_then(|it| it.skin.as_ref()) else {
        continue;
      };

      stats.skinned_submeshes += 1;

      let start: usize = skin.weights.byte_offset as usize;
      let end: usize = start + skin.weights.byte_length as usize;
      let weights: Vec<f32> = package.buffer[start..end]
        .as_chunks::<{ size_of::<f32>() }>()
        .0
        .iter()
        .map(|bytes| f32::from_le_bytes(*bytes))
        .collect();

      stats.vertices_with_stray_skin_weights += weights
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|vertex| (vertex.iter().sum::<f32>() - 1.0).abs() > Self::SKIN_WEIGHT_TOLERANCE)
        .count();
    }
  }

  /// Resolves every submesh's texture reference, counts the formats and returns a finding for each failure.
  fn texture_findings(
    &self,
    stats: &mut OgfVerificationStats,
    textures: &mut OgfTextureResolver,
    path: &Path,
    description: &VisualDescription,
  ) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    let mut is_without_root: bool = false;

    for submesh in &description.submeshes {
      let Some(reference) = submesh.texture_name.as_deref() else {
        continue;
      };

      stats.texture_references += 1;

      let subject: String = format!("{}#{}", self.subject(path), submesh.index);

      match textures.resolve(path, reference) {
        // The root is the visual's, so the first submesh reports it for all of them.
        TextureResolution::NoRoot if is_without_root => {}
        TextureResolution::NoRoot => {
          is_without_root = true;
          stats.visuals_without_root += 1;
          findings.push(Finding::failure(
            RuleId::of_static("ogf.textures.root_missing"),
            Some(self.subject(path)),
            "No directory above the visual holds both meshes and textures, so none of its textures can resolve",
          ));
        }
        TextureResolution::Missing { sources } => {
          stats.missing_texture_references += 1;
          findings.push(Finding::failure(
            RuleId::of_static("ogf.textures.missing"),
            Some(subject),
            format!("'{reference}' does not resolve under {}", sources.join(", ")),
          ));
        }
        // Counted as resolved but left out of the format stats, because its header was not read.
        TextureResolution::Located { search_path, .. } => {
          stats.resolved_texture_references += 1;
          stats.located_texture_references += 1;
          OgfVerificationStats::count(&mut stats.texture_search_paths, search_path);
        }
        // Counted as missing, which leaves the check incomplete, because the root was never searched.
        TextureResolution::RootUnreadable { root, reason } => {
          stats.missing_texture_references += 1;
          findings.push(Finding::failure(
            RuleId::of_static("ogf.textures.root_unreadable"),
            Some(subject),
            format!(
              "'{reference}' was not looked for, {} could not be searched: {reason}",
              format_path(&root)
            ),
          ));
        }
        TextureResolution::Rejected { reason } => {
          stats.missing_texture_references += 1;
          findings.push(Finding::failure(
            RuleId::of_static("ogf.textures.rejected"),
            Some(subject),
            format!("'{reference}' names no path the engine resolves: {reason}"),
          ));
        }
        TextureResolution::Unreadable { path: texture, reason } => {
          stats.unreadable_textures += 1;
          findings.push(Finding::failure(
            RuleId::of_static("ogf.textures.unreadable"),
            Some(subject),
            format!("'{}' would not parse: {reason}", format_path(&texture)),
          ));
        }
        TextureResolution::Resolved {
          search_path,
          format,
          metadata,
          ..
        } => {
          stats.resolved_texture_references += 1;
          OgfVerificationStats::count(&mut stats.texture_search_paths, search_path);
          OgfVerificationStats::count(&mut stats.texture_formats, format);
          OgfVerificationStats::count(
            &mut stats.texture_sizes,
            format!("{}x{}", metadata.width, metadata.height),
          );

          if metadata.mipmap_levels <= 1 {
            stats.textures_without_mipmaps += 1;
          }
        }
      }
    }

    findings
  }

  fn geometry_findings(&self, path: &Path, description: &VisualDescription) -> Vec<Finding> {
    description
      .submeshes
      .iter()
      .filter_map(|submesh: &VisualSubmesh| {
        let (cause, reason) = submesh.skipped()?;
        let rule: &'static str = match cause {
          VisualSkipCause::Unsupported => "ogf.geometry.unsupported",
          VisualSkipCause::Malformed => "ogf.geometry.malformed",
        };

        Some(Finding::failure(
          RuleId::of_static(rule),
          Some(format!("{}#{}", self.subject(path), submesh.index)),
          reason,
        ))
      })
      .collect()
  }

  /// Returns a finding when the geometry exceeds its declared bounding box by more than the tolerance.
  fn bounds_finding(&self, path: &Path, description: &VisualDescription) -> Option<Finding> {
    let computed: &VisualBounds = description.computed_bounds.as_ref()?;
    let declared: &VisualBounds = &description.declared_bounds;

    let side_sum: f32 = (declared.bounding_box.max.x - declared.bounding_box.min.x).abs()
      + (declared.bounding_box.max.y - declared.bounding_box.min.y).abs()
      + (declared.bounding_box.max.z - declared.bounding_box.min.z).abs();
    let tolerance: f32 = (side_sum * BOUNDS_TOLERANCE_RATIO).max(BOUNDS_TOLERANCE_FLOOR);

    let excess: f32 = [
      declared.bounding_box.min.x - computed.bounding_box.min.x,
      declared.bounding_box.min.y - computed.bounding_box.min.y,
      declared.bounding_box.min.z - computed.bounding_box.min.z,
      computed.bounding_box.max.x - declared.bounding_box.max.x,
      computed.bounding_box.max.y - declared.bounding_box.max.y,
      computed.bounding_box.max.z - declared.bounding_box.max.z,
    ]
    .into_iter()
    .fold(0.0, f32::max);

    if excess <= tolerance {
      return None;
    }

    Some(Finding::failure(
      RuleId::of_static("ogf.bounds.outside"),
      Some(self.subject(path)),
      format!(
        "Geometry reaches {excess} past the declared bounding box, tolerance {tolerance}. \
         Declared {} to {}, measured {} to {}",
        Self::describe_point(&declared.bounding_box.min),
        Self::describe_point(&declared.bounding_box.max),
        Self::describe_point(&computed.bounding_box.min),
        Self::describe_point(&computed.bounding_box.max)
      ),
    ))
  }

  /// Formats a corner as `xray-ogf info` prints it.
  fn describe_point(point: &Vector3d) -> String {
    format!("[{}, {}, {}]", point.x, point.y, point.z)
  }

  /// Returns the subject of a finding: the path relative to the swept root, with forward slashes, as `xray-gamedata
  /// verify` names assets.
  fn subject(&self, path: &Path) -> String {
    format_portable_path(path.strip_prefix(self.root).unwrap_or(path))
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use xrf_math::{Aabb, Sphere, Vector3d};
  use xrf_report::Finding;
  use xrf_visual::{VisualBounds, VisualDescription, VisualSkipCause, VisualSubmesh, VisualSubmeshContent};

  use super::OgfVerifier;
  use crate::verify::ogf_texture_resolver::OgfTextureResolver;
  use crate::verify::ogf_verification_stats::OgfVerificationStats;

  fn textured_submesh(index: u32) -> VisualSubmesh {
    VisualSubmesh {
      content: VisualSubmeshContent::Skipped {
        cause: VisualSkipCause::Unsupported,
        reason: String::new(),
      },
      index,
      model_type: 0,
      model_type_label: String::new(),
      shader_name: None,
      texture_name: Some(format!("act\\act_{index}")),
    }
  }

  #[test]
  fn counts_a_visual_outside_any_root_once() {
    let origin: Vector3d = Vector3d::new(0.0, 0.0, 0.0);
    let description: VisualDescription = VisualDescription {
      bones: Vec::new(),
      buffer_length: 0,
      computed_bounds: None,
      declared_bounds: VisualBounds {
        bounding_box: Aabb {
          max: origin,
          min: origin,
        },
        bounding_sphere: Sphere {
          center: origin,
          radius: 0.0,
        },
      },
      embedded_motions: Vec::new(),
      model_type: 0,
      model_type_label: String::new(),
      motion_refs: Vec::new(),
      shader_id: 0,
      source_file: None,
      submeshes: vec![textured_submesh(0), textured_submesh(1)],
      version: 4,
    };
    let mut stats: OgfVerificationStats = OgfVerificationStats::default();
    let findings: Vec<Finding> = OgfVerifier::new(Path::new(""), Vec::new()).texture_findings(
      &mut stats,
      &mut OgfTextureResolver::new(Vec::new()),
      Path::new("rootless.ogf"),
      &description,
    );

    assert_eq!(stats.texture_references, 2);
    assert_eq!(stats.visuals_without_root, 1);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule_id().as_str(), "ogf.textures.root_missing");
  }
}
