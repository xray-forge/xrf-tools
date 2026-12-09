use xrf_chunk::{ChunkLayout, ChunkReader, ChunkWriter, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::{Aabb, AiNodePosition, Vector3d};

use crate::part::editable_binary_part::EditableBinaryPart;
use crate::part::editable_level_part::EditableLevelPart;
use crate::scene::editable_scene_tool::EditableSceneTool;
use crate::tests::fixtures::GUID;
use crate::tool::ai_map::editable_ai_map_node::EditableAiMapNode;
use crate::tool::ai_map::editable_ai_map_params::EditableAiMapParams;
use crate::tool::ai_map::editable_ai_map_tool::EditableAiMapTool;
use crate::tool::detail_object::editable_detail_color_index::EditableDetailColorIndex;
use crate::tool::detail_object::editable_detail_header::EditableDetailHeader;
use crate::tool::detail_object::editable_detail_object::EditableDetailObject;
use crate::tool::detail_object::editable_detail_object_tool::EditableDetailObjectTool;
use crate::tool::wallmark::editable_wallmark::EditableWallmark;
use crate::tool::wallmark::editable_wallmark_bounds::EditableWallmarkBounds;
use crate::tool::wallmark::editable_wallmark_slot::EditableWallmarkSlot;
use crate::tool::wallmark::editable_wallmark_tool::EditableWallmarkTool;
use crate::tool::wallmark::editable_wallmark_vertex::EditableWallmarkVertex;

fn fan() -> Vec<EditableWallmarkVertex> {
  [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.5], [0.0, 1.0, 0.5]]
    .into_iter()
    .enumerate()
    .map(|(index, position)| EditableWallmarkVertex {
      position: Vector3d::from(position),
      color: 0xFF80_8080,
      u: index as f32 * 0.25,
      v: 1.0,
    })
    .collect()
}

fn mark(width: f32) -> EditableWallmark {
  let vertices: Vec<EditableWallmarkVertex> = fan();
  let EditableWallmarkBounds { bbox, bounds } = EditableWallmark::get_bounds(&vertices).unwrap();

  EditableWallmark {
    flags: 0,
    bbox,
    bounds,
    width,
    height: width,
    rotation: 0.0,
    vertices,
  }
}

fn tool() -> EditableWallmarkTool {
  EditableWallmarkTool {
    texture: String::from("decal\\decal_graz2"),
    ..EditableWallmarkTool::new(vec![
      EditableWallmarkSlot {
        shader: String::from("effects\\wallmarkmult"),
        texture: String::from("decal\\decal_graz2"),
        marks: vec![mark(2.5), mark(1.5)],
      },
      EditableWallmarkSlot {
        shader: String::new(),
        texture: String::new(),
        marks: Vec::new(),
      },
    ])
  }
}

#[test]
fn a_wall_mark_tool_saved_as_its_part_reads_back_the_same() -> XrfResult {
  let bytes: Vec<u8> = tool().to_part(GUID)?.write_to_bytes()?;
  let EditableLevelPart::Binary(part) =
    EditableLevelPart::read_from_bytes(bytes.clone(), Some(EditableWallmarkTool::CLASS_ID))?
  else {
    panic!("a wall mark part is chunks");
  };
  let read: EditableWallmarkTool = EditableWallmarkTool::read_from_part(&part)?;

  assert_eq!(part.guid, GUID);
  assert_eq!(
    EditableWallmarkTool {
      layout: ChunkLayout::default(),
      ..read.clone()
    },
    tool(),
    "an empty slot kept as stored"
  );
  assert_eq!(read.to_part(GUID)?.write_to_bytes()?, bytes);

  Ok(())
}

// As GSC's multiplayer scenes keep it.
#[test]
fn a_wall_mark_tool_of_no_decal_reads_back_the_same() -> XrfResult {
  let empty: EditableWallmarkTool = EditableWallmarkTool::new(Vec::new());
  let bytes: Vec<u8> = empty.write_to_bytes()?;
  let read: EditableWallmarkTool = EditableWallmarkTool::read_from_bytes(bytes.clone())?;

  assert!(read.slots.is_empty());
  assert_eq!(read.write_to_bytes()?, bytes);

  Ok(())
}

#[test]
fn a_wall_mark_tool_becomes_the_scene_tool_of_its_part() -> XrfResult {
  let scene_tool: EditableSceneTool = tool().to_scene_tool(GUID)?;

  assert_eq!(scene_tool.get_file_name(0), "wallmark.part");
  assert_eq!(scene_tool.parts, [EditableLevelPart::Binary(tool().to_part(GUID)?)]);
  assert_eq!(
    EditableWallmarkTool {
      layout: ChunkLayout::default(),
      ..EditableWallmarkTool::read_from_scene_tool(&scene_tool)?
    },
    tool()
  );

  Ok(())
}

#[test]
fn reads_a_version_3_stream_as_the_editor_does() -> XrfResult {
  // Version 3 keeps decals in chunk 4 without their size and turn, and its brush shader is replaced on load.
  let mut stream: ChunkWriter = ChunkWriter::new();
  let mut chunk = |id: u32, write: &dyn Fn(&mut ChunkWriter) -> XrfResult| -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    write(&mut writer)?;
    writer.flush_chunk_into(&mut stream.buffer, id)?;

    Ok(())
  };

  chunk(1, &|writer| Ok(writer.write_u16(3)?))?;
  chunk(2, &|writer| Ok(writer.write_u32(1)?))?;
  chunk(3, &|writer| {
    for value in [1.0, 1.0, 0.0] {
      writer.write_f32(value)?;
    }

    writer.write_w1251_string("effects\\wallmarkblend")?;
    writer.write_w1251_string("decal\\decal_graz2")?;

    Ok(())
  })?;
  chunk(4, &|writer| {
    let mut slot: ChunkWriter = ChunkWriter::new();
    let mark: EditableWallmark = mark(1.0);

    slot.write_u32(1)?;
    slot.write_w1251_string("effects\\wallmarkmult")?;
    slot.write_w1251_string("decal\\decal_graz2")?;
    slot.write_u8(mark.flags)?;
    slot.write_xr(&mark.bbox)?;
    slot.write_xr(&mark.bounds)?;
    slot.write_u32(mark.vertices.len() as u32)?;

    for vertex in &mark.vertices {
      vertex.write(&mut slot)?;
    }

    slot.flush_chunk_into(&mut writer.buffer, 0)?;

    Ok(())
  })?;

  let read: EditableWallmarkTool = EditableWallmarkTool::read_from_bytes(stream.buffer)?;

  assert_eq!(read.shader, EditableWallmarkTool::DEFAULT_SHADER);
  assert_eq!(
    read.slots[0].marks,
    [mark(1.0)].map(|mark| EditableWallmark { rotation: 1.0, ..mark })
  );

  Ok(())
}

#[test]
fn refuses_a_stream_the_editor_does_not_load() -> XrfResult {
  let mut stream: ChunkWriter = ChunkWriter::new();
  let mut version: ChunkWriter = ChunkWriter::new();

  version.write_u16(5)?;
  version.flush_chunk_into(&mut stream.buffer, 1)?;

  let foreign: EditableBinaryPart = EditableBinaryPart {
    class_id: 13,
    ..tool().to_part(GUID)?
  };

  assert!(
    EditableWallmarkTool::read_from_bytes(stream.buffer).is_err(),
    "version 5"
  );
  assert!(
    EditableWallmarkTool::read_from_part(&foreign).is_err(),
    "the AI map's part"
  );

  Ok(())
}

fn detail_tool() -> EditableDetailObjectTool {
  EditableDetailObjectTool {
    flags: EditableDetailObjectTool::OBJECTS_DRAW,
    header: EditableDetailHeader {
      version: 3,
      object_count: 2,
      offset_x: -41,
      offset_z: 216,
      size_x: 2,
      size_z: 1,
    },
    objects: vec![
      EditableDetailObject::new("detail\\trava_green", 1.5, 2.0, 0),
      EditableDetailObject {
        density_factor: 0.5,
        ..EditableDetailObject::new("detail\\det_list_01", 0.8, 1.3, EditableDetailObject::NO_WAVING_FLAG)
      },
    ],
    color_indices: vec![EditableDetailColorIndex {
      color: 0x00FF_8000,
      objects: vec![String::from("detail\\trava_green")],
    }],
    slots: vec![[0x0410_03E8, 0xFFFF_F1FF, 0x1111, 0x2222], [0x1234, 0, 0, 0]],
    bbox: Aabb {
      min: Vector3d::new(82.0, -3.5, -432.0),
      max: Vector3d::new(86.0, 12.0, -430.0),
    },
    base_texture: Some(String::from("terrain\\terrain_mp_darkvalley_det")),
    density: 0.3,
    snap_objects: vec![String::from("mp_darkvalley_sector_0")],
    layout: ChunkLayout::default(),
  }
}

#[test]
fn a_detail_object_tool_saved_as_its_part_reads_back_the_same() -> XrfResult {
  let scene_tool: EditableSceneTool = detail_tool().to_scene_tool(GUID)?;
  let EditableLevelPart::Binary(part) = &scene_tool.parts[0] else {
    panic!("a detail part is chunks");
  };
  let bytes: Vec<u8> = part.write_to_bytes()?;
  let EditableLevelPart::Binary(read) = EditableLevelPart::read_from_bytes(bytes.clone(), None)? else {
    panic!("a detail part reads as chunks");
  };

  let mut read_tool: EditableDetailObjectTool = EditableDetailObjectTool::read_from_part(&read)?;

  read_tool.layout = ChunkLayout::default();
  read_tool
    .objects
    .iter_mut()
    .for_each(|object| object.layout = ChunkLayout::default());

  assert_eq!(scene_tool.get_file_name(0), "detail_object.part");
  assert_eq!(read_tool, detail_tool());
  assert_eq!(read.write_to_bytes()?, bytes);
  assert!(
    EditableDetailObjectTool::read_from_scene_tool(&tool().to_scene_tool(GUID)?).is_err(),
    "the wall mark tool's part"
  );

  Ok(())
}

#[test]
fn a_detail_object_takes_the_first_of_a_repeated_chunk_and_keeps_an_unknown_one_as_the_editor_passes_it_over()
-> XrfResult {
  let mut stored: ChunkWriter = ChunkWriter::new();

  for (id, payload) in [
    (0x1000_u32, 1_u32.to_le_bytes().to_vec()),
    (0x0101, b"detail\\trava_green\0".to_vec()),
    (0x0103, 0.25_f32.to_le_bytes().to_vec()),
    (0x0777, vec![7, 7, 7]),
    (0x0102, [1.5_f32.to_le_bytes(), 2.0_f32.to_le_bytes()].concat()),
    (0x0103, 4.0_f32.to_le_bytes().to_vec()),
    (0x0104, 1_u32.to_le_bytes().to_vec()),
  ] {
    stored.write_u32(id)?;
    stored.write_u32(payload.len() as u32)?;
    stored.buffer.extend(payload);
  }

  let object: EditableDetailObject = EditableDetailObject::read(
    &mut ChunkReader::from_vec(stored.flush_chunk_into_buffer(0)?)?.read_child_by_index(0)?,
  )?;
  let mut written: ChunkWriter = ChunkWriter::new();

  object.write(&mut written)?;

  assert_eq!(
    object.density_factor, 0.25,
    "the first density chunk, as `find_chunk` finds it"
  );
  assert_eq!((object.min_scale, object.max_scale), (1.5, 2.0));
  assert_eq!(object.flags, EditableDetailObject::NO_WAVING_FLAG);
  assert_eq!(
    written.buffer, stored.buffer,
    "the unknown and the repeated chunk come back as stored"
  );

  Ok(())
}

fn ai_map_tool() -> EditableAiMapTool {
  EditableAiMapTool {
    flags: 4,
    snap_objects: vec![String::from("labx8_sector_0")],
    ..EditableAiMapTool::new(
      Aabb {
        min: Vector3d::new(-10.0, -2.0, 5.0),
        max: Vector3d::new(10.0, 8.0, 25.0),
      },
      EditableAiMapParams::default(),
      vec![
        EditableAiMapNode {
          links: [1, EditableAiMapNode::NO_LINK, 0x00AB_CDEF, 0],
          plane: 0x8001,
          position: AiNodePosition {
            x: -14,
            y: 13107,
            z: 30,
          },
          flags: 1,
        },
        EditableAiMapNode {
          links: [EditableAiMapNode::NO_LINK; 4],
          plane: 7,
          position: AiNodePosition {
            x: 3,
            y: u16::MAX,
            z: 7,
          },
          flags: 0,
        },
      ],
    )
  }
}

#[test]
fn an_ai_map_tool_saved_as_its_part_reads_back_the_same() -> XrfResult {
  let scene_tool: EditableSceneTool = ai_map_tool().to_scene_tool(GUID)?;
  let EditableLevelPart::Binary(part) = &scene_tool.parts[0] else {
    panic!("an AI map part is chunks");
  };
  let bytes: Vec<u8> = part.write_to_bytes()?;
  let EditableLevelPart::Binary(read) = EditableLevelPart::read_from_bytes(bytes.clone(), None)? else {
    panic!("an AI map part reads as chunks");
  };

  assert_eq!(scene_tool.get_file_name(0), "ai_map.part");
  assert_eq!(
    EditableAiMapTool {
      layout: ChunkLayout::default(),
      ..EditableAiMapTool::read_from_part(&read)?
    },
    ai_map_tool()
  );
  assert_eq!(read.write_to_bytes()?, bytes);
  assert!(
    EditableAiMapTool::read_from_part(&EditableBinaryPart {
      class_id: EditableDetailObjectTool::CLASS_ID,
      ..read
    })
    .is_err(),
    "the detail tool's part"
  );

  Ok(())
}

fn with_chunk(mut stream: Vec<u8>, id: u32) -> XrfResult<Vec<u8>> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  writer.write_u8(0)?;
  writer.flush_chunk_into(&mut stream, id)?;

  Ok(stream)
}

// As a converter such as xray-re adds (`0x7777`).
#[test]
fn each_binary_tool_keeps_a_chunk_it_does_not_save() -> XrfResult {
  let wallmarks: Vec<u8> = with_chunk(tool().write_to_bytes()?, 0x7777)?;
  let details: Vec<u8> = with_chunk(detail_tool().write_to_bytes()?, 0x7777)?;
  let ai_map: Vec<u8> = with_chunk(ai_map_tool().write_to_bytes()?, 0x7777)?;

  assert_eq!(
    EditableWallmarkTool::read_from_bytes(wallmarks.clone())?.write_to_bytes()?,
    wallmarks
  );
  assert_eq!(
    EditableDetailObjectTool::read_from_bytes(details.clone())?.write_to_bytes()?,
    details
  );
  assert_eq!(
    EditableAiMapTool::read_from_bytes(ai_map.clone())?.write_to_bytes()?,
    ai_map
  );

  Ok(())
}

// The level's details index the slots by the header's grid.
#[test]
fn refuses_detail_slots_that_do_not_fill_the_grid() -> XrfResult {
  let mut wider: EditableDetailObjectTool = detail_tool();

  wider.header.size_x = 3;

  assert!(wider.write_to_bytes().is_err(), "a write is refused");

  let mut stream: Vec<u8> = detail_tool().write_to_bytes()?;

  // The version and flags chunks, 12 bytes each, precede the header, whose payload's fifth word is `size_x`.
  stream[48..52].copy_from_slice(&3u32.to_le_bytes());

  assert!(
    EditableDetailObjectTool::read_from_bytes(stream).is_err(),
    "a read is refused"
  );

  Ok(())
}

// A node stands on its cell, the patch size from the world origin, at its height spread across the box.
#[test]
fn unpacks_a_nodes_position_as_the_editor_does() {
  let tool: EditableAiMapTool = ai_map_tool();
  let position: Vector3d = tool.get_node_position(&tool.nodes[0]);

  assert!((position.x + 9.8).abs() < 1e-5, "{position:?}");
  assert!(
    (position.y - 0.0).abs() < 1e-5,
    "a fifth of the way up a box ten high from -2"
  );
  assert!((position.z - 21.0).abs() < 1e-5);
  assert_eq!(tool.get_node_position(&tool.nodes[1]).y, 8.0);

  let mut wide: EditableAiMapTool = ai_map_tool();

  wide.nodes[0].links[0] = EditableAiMapNode::NO_LINK + 1;

  assert!(wide.write_to_bytes().is_err(), "a link past three bytes");
}

#[test]
fn bounds_a_fan_as_the_editor_places_a_decal() {
  let EditableWallmarkBounds { bbox, bounds } = EditableWallmark::get_bounds(&fan()).unwrap();
  let fan_box: Aabb = Aabb {
    min: Vector3d::ZERO,
    max: Vector3d::new(2.0, 1.0, 0.5),
  };

  assert_eq!(bbox.min, Vector3d::new(-0.001, -0.001, -0.001));
  assert_eq!(bbox.max, Vector3d::new(2.0 + 0.001, 1.0 + 0.001, 0.5 + 0.001));
  assert_eq!(
    bounds,
    fan_box.get_bounding_sphere(),
    "the sphere about the box before it grows"
  );
  assert_eq!(EditableWallmark::get_bounds(&[]), None);
}
