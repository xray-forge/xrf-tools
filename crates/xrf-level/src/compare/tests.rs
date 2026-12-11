use uuid::uuid;
use xrf_error::XrfResult;
use xrf_math::{Aabb, Vector3d};

use crate::{
  LevelAiComparer, LevelAiFile, LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion, LevelCformComparer,
  LevelCformFace, LevelCformGeometry, LevelDetailsComparer, LevelDetailsFile, LevelDetailsHeader, LevelDetailsLight,
  LevelDetailsSlot,
};

fn ai_map(change: impl Fn(usize, &mut LevelAiNode)) -> XrfResult<(LevelAiFile, LevelAiNodes)> {
  let nodes: Vec<LevelAiNode> = (0..10)
    .map(|index| {
      let mut node: LevelAiNode = LevelAiNode {
        links: [index + 1; 4],
        high_cover: [5; 4],
        low_cover: [5; 4],
        plane: 7,
        packed_xz: index,
        packed_y: 100,
        light: 0,
      };

      change(index as usize, &mut node);
      node
    })
    .collect();

  Ok((
    LevelAiFile {
      header: LevelAiHeader {
        version: LevelAiVersion::CsCop as u32,
        count: 10,
        size: 0.7,
        size_y: 10.0,
        bounds: Aabb {
          min: Vector3d::new(0.0, 0.0, 0.0),
          max: Vector3d::new(7.0, 10.0, 7.0),
        },
        guid: uuid!("23e55044-10b1-426f-9247-bb680e5fe0c8"),
      },
    },
    LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes)?,
  ))
}

#[test]
fn takes_an_ai_map_for_another_past_a_few_covers_and_no_link() -> XrfResult {
  let reference = ai_map(|_, _| {})?;
  let compare = |change: &dyn Fn(usize, &mut LevelAiNode)| -> XrfResult<Vec<String>> {
    Ok(LevelAiComparer::list_differences(&ai_map(change)?, &reference))
  };

  assert!(
    compare(&|index, node| {
      node.packed_y += 1;
      node.plane -= 1;

      if index == 0 {
        node.high_cover = [6; 4];
      }
    })?
    .is_empty()
  );
  assert_eq!(
    compare(&|index, node| {
      if index < 2 {
        node.low_cover = [6; 4];
        node.links[0] = 9;
        node.packed_y += 2;
      }
    })?,
    [
      "2 of 10 nodes stand or slope otherwise",
      "2 of 10 nodes are linked otherwise",
      "2 of 10 nodes have another cover"
    ]
  );

  Ok(())
}

#[test]
fn tells_collision_by_its_faces_in_any_order() -> XrfResult {
  const TURNED: [u32; 3] = [1, 2, 0];
  const FLIPPED: [u32; 3] = [0, 2, 1];

  // Faces of `corners`, by what is added to the face's number, the list of them turned round with the corners.
  let form = |count: u32, corners: [u32; 3], material: u16| {
    let is_turned: bool = corners == TURNED;
    let vertices: Vec<Vector3d<f32>> = (0..count + 2)
      .map(|index| Vector3d::new(index as f32, (index % 2) as f32, 0.0))
      .collect();
    let mut faces: Vec<LevelCformFace> = (0..count)
      .map(|index| LevelCformFace {
        vertices: corners.map(|corner| index + corner),
        material,
        is_shadow_suppressed: is_turned,
        is_wallmark_suppressed: false,
        sector: 0,
      })
      .collect();

    if is_turned {
      faces.reverse();
    }

    LevelCformGeometry::new(vertices, faces)
  };
  let reference: LevelCformGeometry = form(100, [0, 1, 2], 1)?;

  assert!(LevelCformComparer::list_differences(&form(100, TURNED, 1)?, &reference).is_empty());
  assert!(LevelCformComparer::list_differences(&form(104, [0, 1, 2], 1)?, &reference).is_empty());

  for other in [form(100, [0, 1, 2], 2)?, form(100, FLIPPED, 1)?] {
    assert_eq!(
      LevelCformComparer::list_differences(&other, &reference),
      ["200 of both forms' 200 faces are in one alone"]
    );
  }

  Ok(())
}

#[test]
fn tells_details_by_what_they_plant_and_how_it_is_lit() {
  let details = |change: &dyn Fn(usize, [u32; LevelDetailsSlot::WORDS]) -> [u32; LevelDetailsSlot::WORDS]| {
    let planted: [u32; LevelDetailsSlot::WORDS] = LevelDetailsSlot::with_object([0, 0, 0xFFFF, 0], 0, 0);

    LevelDetailsFile {
      header: LevelDetailsHeader {
        version: LevelDetailsFile::CURRENT_VERSION,
        object_count: 0,
        offset_x: 0,
        offset_z: 0,
        size_x: 10,
        size_z: 10,
      },
      objects: Vec::new(),
      slots: (0..100).map(|index| change(index, planted)).collect(),
    }
  };
  let lit = |sun: u8| LevelDetailsLight {
    sun,
    ..LevelDetailsLight::UNLIT
  };
  let reference: LevelDetailsFile = details(&|_, slot| slot);

  assert!(
    LevelDetailsComparer::list_differences(
      &details(&|index, slot| LevelDetailsSlot::with_light(slot, lit(if index == 0 { 9 } else { 1 }))),
      &reference
    )
    .is_empty()
  );
  assert_eq!(
    LevelDetailsComparer::list_differences(
      &details(&|index, slot| match index {
        0 => LevelDetailsSlot::with_object(slot, 1, 5),
        1..4 => LevelDetailsSlot::with_light(slot, lit(2)),
        _ => slot,
      }),
      &reference
    ),
    [
      "1 of 100 slots plant otherwise",
      "3 of 100 planted slots are lit otherwise"
    ]
  );
}
