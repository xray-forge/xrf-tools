use xray_chunk::{ChunkFieldRecorder, ChunkWriter};
use xray_editable_level::{
  EditableCustomObject, EditableObjectPart, EditableObjectTransform, EditableShape, EditableShapeElement,
  EditableShapeObject, EditableSpawnPointKind, EditableSpawnPointObject,
};
use xray_object_rawdata::ProvenanceSidecar;
use xray_spawn::{AlifeBuiltFields, AlifeObject, AlifeObjectInherited, LevelSpawnFile, LevelSpawnObject, Shape};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_ini::IniSection;
use xrf_math::{Sphere, Vector3d};

use crate::entities::level_entity_decompile::LevelEntityDecompile;
use crate::entities::level_entity_export::LevelEntityExport;
use crate::entities::level_entity_sources::LevelEntitySources;
use crate::entities::level_spawn_data_fields::LevelSpawnDataFields;
use crate::level_decompile_context::LevelDecompileContext;
use crate::provenance::level_scene_disagreement::LevelSceneDisagreement;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::provenance::level_scene_update_packet::LevelSceneUpdatePacket;

/// Converts a level's server entities between the scene's `spawn.part` and the spawn lists of
/// `CSpawnPoint::SSpawnData::ExportGame`: `level.spawn`, and `level_rs.spawn` for multiplayer respawns.
///
/// An export takes an entity's name, position and angles from its spawn point and its volume from the attached shape,
/// not from its spawn data.
pub struct LevelEntityConversion;

impl LevelEntityConversion {
  /// File name of the main spawn list.
  pub const SPAWN_FILE_NAME: &'static str = "level.spawn";
  /// File name of the list of entities that respawn in multiplayer.
  pub const RESPAWN_FILE_NAME: &'static str = "level_rs.spawn";

  /// Name prefix of the shapes attached to decompiled entities.
  pub const SHAPE_PREFIX: &'static str = "shape";

  /// Reserves the name of every entity in `sources`, so that no generated name takes one.
  ///
  /// Call it before any object of the scene is named; [`Self::decompile`] calls it too.
  pub fn reserve_names<'a>(sources: &LevelEntitySources<'a>, context: &mut LevelDecompileContext) {
    let listed = |file: Option<&'a LevelSpawnFile>| file.into_iter().flat_map(|list| &list.objects);

    for name in listed(sources.spawn)
      .chain(listed(sources.respawn))
      .map(|object| object.name.as_str())
      .chain(sources.root.iter().map(|object| object.header.name.as_str()))
    {
      context.names.reserve(name);
    }
  }

  /// Decompiles a level's entities into spawn points: those of `spawn` or the game spawn, then those of `respawn`,
  /// marked to respawn.
  ///
  /// A game spawn's object replaces its `level.spawn` packet of the same name, but keeps that packet's fields xrAI
  /// fills in (`AlifeBuiltFields`), or a fresh entity's where the packet does not read. Objects only the game spawn
  /// holds follow.
  ///
  /// Each object only one of the two holds, or whose packets differ, is recorded as a disagreement; one only
  /// `level.spawn` holds is left out, unless it is a graph point. An update packet is kept where it differs from a
  /// fresh entity's.
  ///
  /// # Errors
  ///
  /// Returns an error when a string field holds a double quote, which cannot be saved, or a game spawn object does not
  /// write. A packet of an unknown class is a finding instead.
  pub fn decompile<'a>(
    sources: &LevelEntitySources<'a>,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<LevelEntityDecompile> {
    let is_kept = |name: &String| !sources.folded.contains(name);
    let list = |file: Option<&'a LevelSpawnFile>| -> Vec<&'a LevelSpawnObject> {
      file
        .map(|list| list.objects.iter().filter(|object| is_kept(&object.name)).collect())
        .unwrap_or_default()
    };
    let spawn: Vec<&LevelSpawnObject> = list(sources.spawn);
    let respawn: Vec<&LevelSpawnObject> = list(sources.respawn);
    let root: Vec<&AlifeObject> = sources
      .root
      .iter()
      .filter(|object| is_kept(&object.header.name))
      .collect();
    let mut decompile: LevelEntityDecompile = LevelEntityDecompile::default();

    Self::reserve_names(sources, context);

    if sources.root.is_empty() {
      Self::decompile_listed(&spawn, Self::SPAWN_FILE_NAME, 0, &mut decompile, context)?;
    } else {
      Self::decompile_root(&spawn, &root, &mut decompile, context)?;
    }

    Self::decompile_listed(
      &respawn,
      Self::RESPAWN_FILE_NAME,
      EditableSpawnPointObject::RESPAWN_ENTITY,
      &mut decompile,
      context,
    )?;

    Ok(decompile)
  }

  /// Decompiles the packets of a spawn list into spawn points of `flags`, refusing those that do not read.
  fn decompile_listed(
    objects: &[&LevelSpawnObject],
    file: &str,
    flags: u8,
    decompile: &mut LevelEntityDecompile,
    context: &mut LevelDecompileContext,
  ) -> XrfResult {
    for object in objects {
      match object.read_alife_object() {
        Ok(entity) => decompile
          .entities
          .push(Self::decompile_entity(&entity, flags, context)?),
        Err(error) => decompile.findings.push(Self::refuse(object, file, &error)),
      }
    }

    Ok(())
  }

  /// Decompiles the game spawn's objects: those named in `level.spawn` in its order, then the others.
  ///
  /// Of the packets the game spawn lacks, only graph points are kept.
  fn decompile_root(
    listed: &[&LevelSpawnObject],
    root: &[&AlifeObject],
    decompile: &mut LevelEntityDecompile,
    context: &mut LevelDecompileContext,
  ) -> XrfResult {
    let mut by_name: HashMap<&str, usize> = HashMap::with_capacity(root.len());
    let mut taken: Vec<bool> = vec![false; root.len()];

    for (index, object) in root.iter().enumerate() {
      by_name.entry(object.header.name.as_str()).or_insert(index);
    }

    for object in listed {
      if let Some(index) = by_name.remove(object.name.as_str()) {
        taken[index] = true;
        Self::decompile_built(root[index], Some(*object), decompile, context)?;
        continue;
      }

      match object.read_alife_object() {
        Ok(entity) if matches!(entity.inherited, AlifeObjectInherited::CseAlifeGraphPoint(_)) => {
          decompile.entities.push(Self::decompile_entity(&entity, 0, context)?);
        }
        Ok(_) => decompile.disagreements.push(LevelSceneDisagreement {
          object: object.name.clone(),
          reason: String::from("only in level.spawn, so left out: the game spawn holds the level"),
        }),
        Err(error) => decompile
          .findings
          .push(Self::refuse(object, Self::SPAWN_FILE_NAME, &error)),
      }
    }

    for (object, _) in root.iter().zip(taken).filter(|(_, taken)| !taken) {
      Self::decompile_built(object, None, decompile, context)?;
    }

    Ok(())
  }

  /// Decompiles a game spawn object into a spawn point, comparing it with its `level.spawn` packet if there is one.
  fn decompile_built(
    built: &AlifeObject,
    listed: Option<&LevelSpawnObject>,
    decompile: &mut LevelEntityDecompile,
    context: &mut LevelDecompileContext,
  ) -> XrfResult {
    let name: &str = &built.header.name;
    let mut entity: AlifeObject = built.clone();
    // xrAI overwrites these, so they come from the editor's packet in `level.spawn`, or from a fresh entity if it does
    // not read.
    let editor_fields: AlifeBuiltFields = listed
      .and_then(|listed| listed.read_alife_object().ok())
      .map_or(AlifeBuiltFields::UNBUILT, |listed| listed.get_built_fields());

    entity.set_built_fields(&editor_fields);

    let disagreement: Option<&str> = match listed {
      None => Some("only in the game spawn"),
      // Compared as bytes, since a negative zero equals a positive one as a float.
      Some(listed) if Self::get_spawn_packet(&entity)? != Self::get_listed_packet(listed)? => {
        Some("its spawn packet differs from level.spawn's past the fields xrAI fills in")
      }
      Some(_) => None,
    };

    if let Some(reason) = disagreement {
      decompile.disagreements.push(LevelSceneDisagreement {
        object: name.to_owned(),
        reason: reason.to_owned(),
      });
    }

    let stored: Vec<u8> = Self::get_update_packet(built)?;

    if stored != Self::get_update_packet(&built.get_fresh_entity()?)? {
      decompile.update_packets.push(LevelSceneUpdatePacket {
        object: name.to_owned(),
        bytes: ProvenanceSidecar::format_hex(&stored),
      });
    }

    decompile.entities.push(Self::decompile_entity(&entity, 0, context)?);

    Ok(())
  }

  fn get_update_packet(object: &AlifeObject) -> XrfResult<Vec<u8>> {
    let mut bytes: ChunkWriter = ChunkWriter::new();

    object.write_update_packet(&mut bytes)?;

    Ok(bytes.buffer)
  }

  fn get_spawn_packet(object: &AlifeObject) -> XrfResult<Vec<u8>> {
    let mut bytes: ChunkWriter = ChunkWriter::new();

    object.write_spawn_packet(&mut bytes)?;

    Ok(bytes.buffer)
  }

  fn get_listed_packet(object: &LevelSpawnObject) -> XrfResult<Vec<u8>> {
    let mut bytes: ChunkWriter = ChunkWriter::new();

    object.write(&mut bytes)?;

    Ok(bytes.buffer)
  }

  fn refuse(object: &LevelSpawnObject, file: &str, error: &XrfError) -> LevelSceneFinding {
    LevelSceneFinding {
      file: file.to_owned(),
      object: object.name.clone(),
      reason: format!("section '{}': {error}", object.section),
    }
  }

  /// Exports the part's entities into spawn lists, each numbered from zero in the part's order.
  ///
  /// # Errors
  ///
  /// Returns an error naming a spawn point whose data does not read as its section's class, whose class has a volume
  /// but no attached shape, or whose packet does not write.
  pub fn export(part: &EditableObjectPart<EditableSpawnPointObject>) -> XrfResult<LevelEntityExport> {
    let mut spawn: Vec<LevelSpawnObject> = Vec::new();
    let mut respawn: Vec<LevelSpawnObject> = Vec::new();

    for point in &part.objects {
      let EditableSpawnPointKind::Entity { section, flags, data } = &point.kind else {
        continue;
      };
      let list: &mut Vec<LevelSpawnObject> = if flags & EditableSpawnPointObject::RESPAWN_ENTITY == 0 {
        &mut spawn
      } else {
        &mut respawn
      };
      let id: u32 = u32::try_from(list.len())
        .map_err(|_| XrfError::invalid("A spawn list holds more entities than its chunk ids number"))?;

      list.push(
        Self::export_entity(point, section, data, id)
          .map_err(|error| XrfError::invalid(format!("Spawn point '{}': {error}", point.object.name)))?,
      );
    }

    let into_file = |objects: Vec<LevelSpawnObject>| (!objects.is_empty()).then_some(LevelSpawnFile { objects });

    Ok(LevelEntityExport {
      spawn: into_file(spawn),
      respawn: into_file(respawn),
    })
  }

  /// Decompiles a packet into a spawn point at its place and under its name, with its volume attached as an unturned
  /// shape.
  fn decompile_entity(
    entity: &AlifeObject,
    flags: u8,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<EditableSpawnPointObject> {
    let mut recorder: ChunkFieldRecorder = ChunkFieldRecorder::new();
    let mut data: IniSection = IniSection::new("spawndata");

    entity.write_spawn_packet(&mut recorder)?;
    LevelSpawnDataFields::write_section(&recorder.into_fields(), &mut data)?;

    let position: Vector3d = entity.header.position;
    let attached: Option<EditableShapeObject> = entity.inherited.get_shapes().map(|shapes| EditableShapeObject {
      object: EditableCustomObject::new(
        context.names.get_next(Self::SHAPE_PREFIX),
        EditableObjectTransform {
          position,
          ..EditableObjectTransform::default()
        },
      ),
      shape: EditableShape {
        usage: 0,
        elements: shapes.iter().map(Self::get_element).collect(),
      },
    });

    Ok(EditableSpawnPointObject {
      object: EditableCustomObject::new(
        entity.header.name.clone(),
        EditableObjectTransform {
          position,
          rotation: entity.header.direction,
          scale: Vector3d::ONE,
        },
      ),
      kind: EditableSpawnPointKind::Entity {
        section: entity.header.section.clone(),
        flags,
        data,
      },
      attached,
    })
  }

  /// Exports a spawn point's packet as `ExportGame` writes it, with the attached shape's scale applied to its volume.
  fn export_entity(
    point: &EditableSpawnPointObject,
    section: &str,
    data: &IniSection,
    id: u32,
  ) -> XrfResult<LevelSpawnObject> {
    let mut entity: AlifeObject = LevelSpawnDataFields::read_entity(data)?;

    if entity.header.section != section {
      return Err(XrfError::invalid(format!(
        "its spawn data is of section '{}', the entity of '{section}'",
        entity.header.section
      )));
    }

    entity.header.name.clone_from(&point.object.name);
    entity.header.position = point.object.transform.position;
    entity.header.direction = point.object.transform.rotation;

    if let Some(shapes) = entity.inherited.get_shapes_mut() {
      let attached: &EditableShapeObject = point
        .attached
        .as_ref()
        .ok_or_else(|| XrfError::invalid("its entity has a volume, so it must hold a shape attached"))?;

      *shapes = attached
        .get_scaled_elements()
        .into_iter()
        .map(Self::get_shape)
        .collect();
    }

    LevelSpawnObject::from_alife_object(id, &entity)
  }

  fn get_element(shape: &Shape) -> EditableShapeElement {
    match shape {
      Shape::Sphere(sphere) => EditableShapeElement::Sphere {
        center: sphere.center,
        radius: sphere.radius,
      },
      Shape::Box(matrix) => EditableShapeElement::Box(*matrix),
    }
  }

  fn get_shape(element: EditableShapeElement) -> Shape {
    match element {
      EditableShapeElement::Sphere { center, radius } => Shape::Sphere(Sphere { center, radius }),
      EditableShapeElement::Box(matrix) => Shape::Box(matrix),
    }
  }
}
