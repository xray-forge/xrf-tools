use xrf_level::{LevelDynamicLight, LevelFogVolume, LevelSndEnvFile};
use xrf_level_source::LevelPlacements;
use xrf_math::glam::Vec3;
use xrf_math::{Matrix4x4, Vector3d};
use xrf_visual::VisualTransform;

use crate::objects::{
  LevelObject, LevelObjectId, LevelObjectKind, LevelObjectLight, LevelObjectPlacement, LevelObjectShape,
  LevelObjectsDescription, LevelPlacementDetails, LevelPlacementFile, LevelSoundWindow,
};

impl LevelObjectsDescription {
  /// `eGameIDSingle`, the game type bit that plants a system in single player (`CLevel::Load_GameSpecific_After`).
  const SINGLE_PLAYER: u16 = 1;

  /// Corners of a `level.snd_env` box; the editor writes each volume as a whole box.
  const SOUND_BOX_CORNERS: usize = 8;
  const SOUND_BOX_FACES: usize = 12;

  /// Adds companion file placements in file order: single-player particles, static sounds, sound environment boxes, fog
  /// volumes, environment modifiers and respawn points.
  pub(super) fn add_placements(objects: &mut Vec<LevelObject>, placements: &LevelPlacements) {
    for (index, planted) in placements
      .particles
      .iter()
      .flat_map(|file| file.placements.iter().enumerate())
    {
      if planted.game_types.is_none_or(|types| types & Self::SINGLE_PLAYER != 0) {
        objects.push(LevelObject::from(PlacementRecord {
          file: LevelPlacementFile::Particles,
          index,
          kind: LevelObjectKind::StaticParticles,
          name: planted.effect.clone(),
          space: PlacementSpace::at(Self::get_place(&planted.get_position())),
          details: LevelPlacementDetails::Particles {
            effect: planted.effect.clone(),
          },
        }));
      }
    }

    for (index, sound) in placements.sounds.iter().flat_map(|file| file.sounds.iter().enumerate()) {
      objects.push(LevelObject::from(PlacementRecord {
        file: LevelPlacementFile::Sounds,
        index,
        kind: LevelObjectKind::StaticSounds,
        name: sound.sound.clone(),
        space: PlacementSpace::at(Self::get_place(&sound.position)),
        details: LevelPlacementDetails::Sound {
          sound: sound.sound.clone(),
          volume: sound.volume,
          frequency: sound.frequency,
          active: LevelSoundWindow::from(&sound.active),
          play: LevelSoundWindow::from(&sound.play),
          pause: LevelSoundWindow::from(&sound.pause),
        },
      }));
    }

    if let Some(file) = &placements.sound_environments {
      for (index, corners) in file
        .vertices
        .as_chunks::<{ Self::SOUND_BOX_CORNERS }>()
        .0
        .iter()
        .enumerate()
      {
        let Some(corner_box) = Self::find_corner_box(corners) else {
          continue;
        };
        let SoundEnvironmentPair { outer, inner } = SoundEnvironmentPair::of(file, index);

        objects.push(LevelObject::from(PlacementRecord {
          file: LevelPlacementFile::SoundEnvironments,
          index,
          kind: LevelObjectKind::SoundEnvironments,
          name: format!("{outer} / {inner}"),
          space: PlacementSpace {
            transform: Self::get_renderer_place(corner_box.center),
            shapes: vec![LevelObjectShape::Box {
              axes: corner_box.axes,
              center: Vector3d::new(0.0, 0.0, 0.0),
            }],
          },
          details: LevelPlacementDetails::SoundEnvironment { outer, inner },
        }));
      }
    }

    for (index, volume) in placements
      .fog_volumes
      .iter()
      .flat_map(|file| file.volumes.iter().enumerate())
    {
      objects.push(LevelObject::from(PlacementRecord {
        file: LevelPlacementFile::FogVolumes,
        index,
        kind: LevelObjectKind::FogVolumes,
        name: volume.profile.clone(),
        space: Self::place_fog_volume(volume),
        details: LevelPlacementDetails::FogVolume {
          profile: volume.profile.clone(),
          obstacles: volume.obstacles.len() as u32,
        },
      }));
    }

    for (index, modifier) in placements
      .env_modifiers
      .iter()
      .flat_map(|file| file.modifiers.iter().enumerate())
    {
      objects.push(LevelObject::from(PlacementRecord {
        file: LevelPlacementFile::EnvModifiers,
        index,
        kind: LevelObjectKind::EnvModifiers,
        name: format!("modifier {index}"),
        space: PlacementSpace {
          transform: Self::get_place(&modifier.position),
          shapes: vec![LevelObjectShape::Sphere {
            center: Vector3d::new(0.0, 0.0, 0.0),
            radius: modifier.radius,
          }],
        },
        details: LevelPlacementDetails::from(modifier),
      }));
    }

    for (index, point) in placements.game.iter().flat_map(|file| file.rpoints.iter().enumerate()) {
      let role: String = point
        .get_kind_label()
        .map_or_else(|| format!("type {}", point.kind), str::to_owned);

      objects.push(LevelObject::from(PlacementRecord {
        file: LevelPlacementFile::RespawnPoints,
        index,
        kind: LevelObjectKind::RespawnPoints,
        name: if point.profile.is_empty() {
          format!("{role}, team {}", point.team)
        } else {
          point.profile.clone()
        },
        space: PlacementSpace::at(Self::get_place(&point.position)),
        details: LevelPlacementDetails::RespawnPoint {
          role,
          team: point.team,
          game_types: point.game_types,
          profile: point.profile.clone(),
        },
      }));
    }
  }

  /// Adds the bundle's static lights, except the sun, which the environment drives.
  pub(super) fn add_lights(objects: &mut Vec<LevelObject>, lights: &[LevelDynamicLight]) {
    objects.extend(
      lights
        .iter()
        .enumerate()
        .filter(|(_, light)| !light.is_sun())
        .map(|(index, light)| LevelObject {
          light: Some(LevelObjectLight::from(light)),
          ..LevelObject::new(
            LevelObjectId::Light { index: index as u32 },
            LevelObjectKind::Lights,
            format!("light {index}"),
            Self::get_place(&light.position),
          )
        }),
    );
  }

  /// Finds a box from its eight engine-space corners: the two shortest edges from a corner and the most perpendicular
  /// third. `None` when the corners span no box.
  fn find_corner_box(corners: &[Vector3d]) -> Option<CornerBox> {
    let points: Vec<Vec3> = corners
      .iter()
      .map(|corner| Vec3::from(LevelObject::convert_to_renderer_space(corner)))
      .collect();
    let first: Vec3 = *points.first()?;
    let mut spans: Vec<Vec3> = points.iter().skip(1).map(|point| *point - first).collect();

    spans.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));

    let [a, b]: [Vec3; 2] = [*spans.first()?, *spans.get(1)?];
    let normal: Vec3 = a.cross(b).normalize_or_zero();
    let c: Vec3 = spans.iter().skip(2).copied().max_by(|left, right| {
      let squareness = |span: &Vec3| span.dot(normal).abs() / span.length().max(f32::EPSILON);

      squareness(left).total_cmp(&squareness(right))
    })?;

    (normal != Vec3::ZERO && c.length() > f32::EPSILON).then(|| CornerBox {
      center: points.iter().copied().sum::<Vec3>() / points.len() as f32,
      axes: [a, b, c].map(Vector3d::from),
    })
  }

  /// Places a fog volume: its matrix's unit cube and each obstacle's cube, about the volume's centre.
  fn place_fog_volume(volume: &LevelFogVolume) -> PlacementSpace {
    let center: Vec3 = Vec3::from(LevelObject::convert_to_renderer_space(&Self::get_matrix_row(
      &volume.transform,
      3,
    )));
    let to_box = |matrix: &Matrix4x4| -> LevelObjectShape {
      let at: Vec3 = Vec3::from(LevelObject::convert_to_renderer_space(&Self::get_matrix_row(matrix, 3)));

      LevelObjectShape::Box {
        axes: [0, 1, 2].map(|row| LevelObject::convert_to_renderer_space(&Self::get_matrix_row(matrix, row))),
        center: Vector3d::from(at - center),
      }
    };

    PlacementSpace {
      transform: Self::get_renderer_place(center),
      shapes: std::iter::once(&volume.transform)
        .chain(&volume.obstacles)
        .map(to_box)
        .collect(),
    }
  }

  /// Returns `Fmatrix` row `i`, `j`, `k` or `c` by index.
  fn get_matrix_row(matrix: &Matrix4x4, row: usize) -> Vector3d {
    let at: usize = row * 4;

    Vector3d::new(matrix.values[at], matrix.values[at + 1], matrix.values[at + 2])
  }

  /// Returns an unrotated transform at a renderer-space point.
  fn get_renderer_place(center: Vec3) -> VisualTransform {
    VisualTransform {
      c: Vector3d::from(center),
      ..Self::get_place(&Vector3d::new(0.0, 0.0, 0.0))
    }
  }
}

/// Companion file record as a level object: file and index, kind and name, placement and space, and file data.
struct PlacementRecord {
  file: LevelPlacementFile,
  index: usize,
  kind: LevelObjectKind,
  name: String,
  space: PlacementSpace,
  details: LevelPlacementDetails,
}

impl From<PlacementRecord> for LevelObject {
  fn from(record: PlacementRecord) -> Self {
    Self {
      placement: Some(LevelObjectPlacement {
        shapes: record.space.shapes,
        details: record.details,
      }),
      ..Self::new(
        LevelObjectId::Placement {
          file: record.file,
          index: record.index as u32,
        },
        record.kind,
        record.name,
        record.space.transform,
      )
    }
  }
}

/// Placement `XFORM` in renderer space and the shapes it covers there; none at a point.
struct PlacementSpace {
  transform: VisualTransform,
  shapes: Vec<LevelObjectShape>,
}

impl PlacementSpace {
  /// Creates a point placement at `transform`.
  fn at(transform: VisualTransform) -> Self {
    Self {
      transform,
      shapes: Vec::new(),
    }
  }
}

/// `level.snd_env` box in renderer space: centre and three edges.
struct CornerBox {
  center: Vec3,
  axes: [Vector3d; 3],
}

/// Reverb environments outside and inside a sound box, by name.
struct SoundEnvironmentPair {
  outer: String,
  inner: String,
}

impl SoundEnvironmentPair {
  /// Reads the environments of box `index` in `file`: its first face's front and back, as the editor writes them.
  fn of(file: &LevelSndEnvFile, index: usize) -> Self {
    let face = file.faces.get(index * LevelObjectsDescription::SOUND_BOX_FACES);
    let name = |name: Option<&str>| name.unwrap_or("unnamed").to_owned();

    Self {
      outer: name(face.and_then(|face| file.get_front_environment(face))),
      inner: name(face.and_then(|face| file.get_back_environment(face))),
    }
  }
}
