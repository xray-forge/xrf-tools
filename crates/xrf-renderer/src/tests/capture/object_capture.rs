use image::RgbaImage;
use xrf_error::XrfResult;
use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING, RENDER_OBJECT_MOST_PIXELS, RENDER_OBJECT_MOST_SUPERSAMPLING, RenderCapture,
  RenderLighting, RenderObjectCapture, RenderObjectLight, RenderObjectLook, RenderViewOptions,
};

use crate::capture::capture_plan::CapturePlan;
use crate::capture::capture_shot::CaptureShot;
use crate::capture::object::object_capture_look::ObjectCaptureLook;
use crate::capture::object::object_picture::ObjectPicture;
use crate::capture::object::object_shot::ObjectShot;

/// The most pixels a side the GPUs in use draw.
const MOST_TEXTURE: u32 = 16_384;

/// The corners of a box standing on the ground away from the origin: a metre along x, a fifth up, a tenth along z.
const CORNERS: [Vec3; 8] = [
  Vec3::new(3.0, 1.0, -2.0),
  Vec3::new(4.0, 1.0, -2.0),
  Vec3::new(3.0, 1.2, -2.0),
  Vec3::new(4.0, 1.2, -2.0),
  Vec3::new(3.0, 1.0, -1.9),
  Vec3::new(4.0, 1.0, -1.9),
  Vec3::new(3.0, 1.2, -1.9),
  Vec3::new(4.0, 1.2, -1.9),
];

/// The box's picture from the front, five by two cells.
fn capture() -> RenderObjectCapture {
  RenderObjectCapture {
    center: [3.5, 1.1, -1.95],
    radius: 0.52,
    yaw: 0.0,
    pitch: 0.0,
    roll: 0.0,
    field_of_view: 24.0,
    time: 0.0,
    width: 500,
    height: 200,
    margin: 0.05,
    supersampling: 2,
    settle_frames: 8,
    texture_filtering: RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING,
    look: RenderObjectLook::default(),
  }
}

/// Where a point lands in what a shot draws, in its pixels from the top left.
fn get_pixel(shot: &ObjectShot, point: Vec3) -> Vec2 {
  let clip: Vec4 = shot.get_view().get_view_projection() * point.extend(1.0);
  let (width, height): (u32, u32) = shot.get_drawn_size();

  Vec2::new(
    (clip.x / clip.w * 0.5 + 0.5) * width as f32,
    (0.5 - clip.y / clip.w * 0.5) * height as f32,
  )
}

/// The first and last points of the box in what a shot draws.
fn get_bounds(shot: &ObjectShot) -> (Vec2, Vec2) {
  CORNERS
    .iter()
    .map(|corner| get_pixel(shot, *corner))
    .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(least, most), pixel| {
      (least.min(pixel), most.max(pixel))
    })
}

/// What a shot draws of the box: its bounds covered, over nothing.
fn draw(shot: &ObjectShot) -> RenderCapture {
  let (least, most): (Vec2, Vec2) = get_bounds(shot);
  let (width, height): (u32, u32) = shot.get_drawn_size();
  let mut pixels: Vec<u8> = Vec::new();

  for y in 0..height {
    for x in 0..width {
      let middle: Vec2 = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
      let is_covered: bool = middle.cmpge(least).all() && middle.cmple(most).all();

      pixels.extend(if is_covered { [90, 80, 70, 255] } else { [0; 4] });
    }
  }

  RenderCapture {
    width,
    height,
    pixels,
    frame: 0,
  }
}

/// The shot a capture's framing view leads to.
fn fit(capture: RenderObjectCapture) -> XrfResult<ObjectShot> {
  let framing: ObjectShot = ObjectShot::new_framing(capture, MOST_TEXTURE)?;

  framing.fit(&draw(&framing))
}

#[test]
fn fits_the_tighter_side_to_its_margin_and_centres_the_other() -> XrfResult {
  let long: ObjectShot = fit(capture())?;
  let (least, most): (Vec2, Vec2) = get_bounds(&long);

  // Drawn twice over: a twentieth of a thousand pixels is kept empty on each side of a box this long.
  assert_eq!(long.get_drawn_size(), (1000, 400));
  assert!((least.x - 50.0).abs() < 3.0, "{least}");
  assert!((most.x - 950.0).abs() < 3.0, "{most}");
  assert!((least.y + most.y - 400.0).abs() < 3.0, "{least} {most}");

  // Stood on its end it is as high as it was long, and the height is what holds it.
  let upright: ObjectShot = fit(RenderObjectCapture {
    roll: 90.0,
    ..capture()
  })?;
  let (least, most): (Vec2, Vec2) = get_bounds(&upright);

  assert!((least.y - 20.0).abs() < 2.0, "{least}");
  assert!((most.y - 380.0).abs() < 2.0, "{most}");
  assert!((least.x + most.x - 1000.0).abs() < 3.0, "{least} {most}");

  Ok(())
}

#[test]
fn keeps_the_viewer_and_the_proportions_through_the_fit() -> XrfResult {
  for field_of_view in [0.0, 24.0, 90.0] {
    let asked: RenderObjectCapture = RenderObjectCapture {
      field_of_view,
      yaw: 40.0,
      pitch: 20.0,
      ..capture()
    };
    let framing: ObjectShot = ObjectShot::new_framing(asked, MOST_TEXTURE)?;
    let fitted: ObjectShot = framing.fit(&draw(&framing))?;

    assert_eq!(framing.get_view().position, fitted.get_view().position);
    assert_eq!(fitted.get_view().is_orthographic(), field_of_view == 0.0);

    // A fit scales what the framing view showed alike across and down, whatever the picture's own proportions.
    let side =
      |shot: &ObjectShot, from: usize, to: usize| get_pixel(shot, CORNERS[to]) - get_pixel(shot, CORNERS[from]);
    let along: Vec2 = side(&fitted, 0, 1) / side(&framing, 0, 1);
    let up: Vec2 = side(&fitted, 0, 2) / side(&framing, 0, 2);

    assert!((along.x / along.y - 1.0).abs() < 1e-2, "{field_of_view}: {along}");
    assert!((up.y / along.x - 1.0).abs() < 1e-2, "{field_of_view}: {up} {along}");
  }

  Ok(())
}

#[test]
fn turns_the_viewer_about_the_object() -> XrfResult {
  let view = |yaw: f32, pitch: f32, roll: f32| -> XrfResult<ObjectShot> {
    ObjectShot::new_framing(
      RenderObjectCapture {
        yaw,
        pitch,
        roll,
        ..capture()
      },
      MOST_TEXTURE,
    )
  };
  let center: Vec3 = Vec3::from(capture().center);
  let get_side = |shot: &ObjectShot| (shot.get_view().position - center).normalize();

  assert!(get_side(&view(0.0, 0.0, 0.0)?).abs_diff_eq(Vec3::Z, 1e-5));
  assert!(get_side(&view(90.0, 0.0, 0.0)?).abs_diff_eq(Vec3::X, 1e-5));
  assert!(get_side(&view(0.0, 90.0, 0.0)?).abs_diff_eq(Vec3::Y, 1e-5));

  // Turned counter-clockwise a quarter, what was to the right stands on top.
  let turned: ObjectShot = view(0.0, 0.0, 90.0)?;
  let (middle, right): (Vec2, Vec2) = (get_pixel(&turned, center), get_pixel(&turned, center + Vec3::X * 0.5));

  assert!((right.x - middle.x).abs() < 1e-2, "{middle} {right}");
  assert!(right.y < middle.y - 100.0, "{middle} {right}");

  Ok(())
}

#[test]
fn stands_its_lights_about_the_picture() -> XrfResult {
  let light = |angle: f32, elevation: f32| RenderObjectLight {
    angle,
    elevation,
    intensity: 1.0,
    color: [1.0, 0.5, 0.25],
  };
  let shot: ObjectShot = ObjectShot::new_framing(
    RenderObjectCapture {
      yaw: 90.0,
      look: RenderObjectLook {
        key: light(90.0, 0.0),
        rim: light(0.0, 0.0),
        reflections: 0.5,
        ..RenderObjectLook::default()
      },
      ..capture()
    },
    MOST_TEXTURE,
  )?;
  let lighting: RenderLighting = ObjectCaptureLook::create_lighting(&shot.capture);

  // Seen from +x the picture's right is -z: the key light shines down from the top, the rim in from the right.
  assert!(lighting.sun_direction.abs_diff_eq(Vec3::NEG_Y, 1e-5));
  assert_eq!(lighting.directional_lights.len(), 1, "a light switched off is none");
  assert!(lighting.directional_lights[0].direction.abs_diff_eq(Vec3::Z, 1e-5));
  assert_eq!(lighting.directional_lights[0].color, Vec3::new(1.0, 0.5, 0.25));
  assert!(ObjectShot::get_light_direction(&shot.capture, &light(0.0, 90.0)).abs_diff_eq(Vec3::NEG_X, 1e-5));
  assert_eq!(lighting.studio, 0.5);

  Ok(())
}

#[test]
fn shows_its_whole_sphere_live_whatever_the_viewport() -> XrfResult {
  let framing: ObjectShot = ObjectShot::new_framing(capture(), MOST_TEXTURE)?;
  let side: f32 = ObjectShot::FRAMING_PIXELS as f32;

  for (width, height) in [(1200, 300), (300, 1200), (700, 700)] {
    let live: ObjectShot = ObjectShot::new_live(capture(), (width, height));
    let least: f32 = width.min(height) as f32;

    assert_eq!(live.get_view().position, framing.get_view().position);

    for corner in CORNERS {
      // The framing view's square stands in the middle of the viewport, filling its shorter side.
      let expected: Vec2 =
        (get_pixel(&framing, corner) / side - 0.5) * least + Vec2::new(width as f32, height as f32) * 0.5;

      assert!(get_pixel(&live, corner).abs_diff_eq(expected, 0.05));
    }
  }

  Ok(())
}

#[test]
fn shows_an_object_live_by_its_capture_s_look_over_the_viewport_s_backdrop() {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.asset.backdrop = Some([0.2, 0.3, 0.4]);
  options.asset.checker = 6.0;

  let mut live: RenderViewOptions = ObjectCaptureLook::create_live(&capture(), &options);

  assert_eq!(live.asset.object, Some(capture()));
  assert_eq!(live.asset.backdrop, Some([0.2, 0.3, 0.4]));

  live.asset.object = None;
  live.asset.backdrop = Some([0.0; 3]);

  assert_eq!(live, ObjectCaptureLook::create(&capture()));
}

#[test]
fn plans_its_shot_once_its_framing_view_is_back() -> XrfResult {
  let mut plan: CapturePlan = CapturePlan::new_object(capture(), MOST_TEXTURE)?;
  let framing: ObjectShot = plan.framing.expect("an object is framed first");

  assert!(plan.shots.is_empty());
  assert_eq!(plan.get_shot_count(), 1);

  plan.frame(&draw(&framing))?;

  assert_eq!(plan.shots, vec![CaptureShot::Object(fit(capture())?)]);
  assert_eq!(plan.get_shot_count(), 1);

  Ok(())
}

#[test]
fn refuses_an_object_showing_nothing() -> XrfResult {
  let framing: ObjectShot = ObjectShot::new_framing(capture(), MOST_TEXTURE)?;
  let (width, height): (u32, u32) = framing.get_drawn_size();
  let faint: [u8; 4] = [ObjectPicture::LEAST_SEEN - 1, 0, 0, 0];
  let empty: RenderCapture = RenderCapture {
    width,
    height,
    pixels: faint.repeat((width * height) as usize),
    frame: 0,
  };

  assert!(framing.fit(&empty).is_err());

  Ok(())
}

#[test]
fn refuses_what_it_cannot_draw() {
  let refused: [RenderObjectCapture; 11] = [
    RenderObjectCapture {
      radius: 0.0,
      ..capture()
    },
    RenderObjectCapture {
      center: [0.0, f32::NAN, 0.0],
      ..capture()
    },
    RenderObjectCapture {
      yaw: f32::INFINITY,
      ..capture()
    },
    RenderObjectCapture {
      field_of_view: 91.0,
      ..capture()
    },
    RenderObjectCapture {
      field_of_view: f32::NAN,
      ..capture()
    },
    RenderObjectCapture {
      time: -1.0,
      ..capture()
    },
    RenderObjectCapture {
      margin: 0.5,
      ..capture()
    },
    RenderObjectCapture { width: 0, ..capture() },
    RenderObjectCapture {
      height: RENDER_OBJECT_MOST_PIXELS + 1,
      ..capture()
    },
    RenderObjectCapture {
      supersampling: RENDER_OBJECT_MOST_SUPERSAMPLING + 1,
      ..capture()
    },
    RenderObjectCapture {
      width: RENDER_OBJECT_MOST_PIXELS,
      supersampling: RENDER_OBJECT_MOST_SUPERSAMPLING,
      ..capture()
    },
  ];

  for capture in refused {
    assert!(
      ObjectShot::new_framing(capture, MOST_TEXTURE).is_err(),
      "drew {capture:?}"
    );
  }
}

#[test]
fn cuts_the_object_out_with_straight_alpha() -> XrfResult {
  let shot: ObjectShot = ObjectShot {
    drawn: (8, 2),
    ..fit(RenderObjectCapture {
      width: 4,
      height: 1,
      ..capture()
    })?
  };
  // Over black, from the left: the object, half of it, a glow of half its brightness, and nothing.
  let row: [[u8; 4]; 8] = [
    [200, 100, 50, 255],
    [200, 100, 50, 255],
    [200, 100, 50, 255],
    [0, 0, 0, 0],
    [128, 64, 0, 0],
    [128, 64, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ];
  let picture: RgbaImage = ObjectPicture::reduce(
    &shot,
    RenderCapture {
      width: 8,
      height: 2,
      pixels: row.iter().chain(&row).flatten().copied().collect(),
      frame: 0,
    },
  )?;
  let [object, edge, glow, nothing]: [[u8; 4]; 4] = [0, 1, 2, 3].map(|x| picture.get_pixel(x, 0).0);

  assert_eq!(object, [200, 100, 50, 255]);
  assert!((90..200).contains(&edge[3]), "{edge:?}");
  // The edge keeps the object's own colour, the glow the hue it adds.
  assert!(edge[0].abs_diff(200) <= 12 && edge[1].abs_diff(100) <= 12, "{edge:?}");
  assert!(glow[0] >= 250 && glow[1].abs_diff(128) <= 6, "{glow:?}");
  assert!(nothing[3] < 12, "{nothing:?}");

  // What was not drawn at the shot's size is refused.
  assert!(
    ObjectPicture::reduce(
      &shot,
      RenderCapture {
        width: 4,
        height: 1,
        pixels: vec![0; 16],
        frame: 0,
      }
    )
    .is_err()
  );

  Ok(())
}

#[test]
fn crispens_the_object_within_its_outline() -> XrfResult {
  let reduce = |sharpness: f32| -> XrfResult<[[u8; 4]; 4]> {
    let shot: ObjectShot = ObjectShot {
      drawn: (4, 1),
      ..fit(RenderObjectCapture {
        width: 4,
        height: 1,
        supersampling: 1,
        look: RenderObjectLook {
          sharpness,
          ..RenderObjectLook::default()
        },
        ..capture()
      })?
    };
    let row: [[u8; 4]; 4] = [[100, 100, 100, 255], [100, 100, 100, 255], [140, 100, 20, 255], [0; 4]];
    let picture: RgbaImage = ObjectPicture::reduce(
      &shot,
      RenderCapture {
        width: 4,
        height: 1,
        pixels: row.as_flattened().to_vec(),
        frame: 0,
      },
    )?;

    Ok([0, 1, 2, 3].map(|x| picture.get_pixel(x, 0).0))
  };
  let [even, beside, last, nothing]: [[u8; 4]; 4] = reduce(0.5)?;

  assert_eq!(reduce(0.0)?[2], [140, 100, 20, 255]);
  // Flat colour stays, a change grows on both sides, and the background beside the outline has no say.
  assert_eq!(even, [100, 100, 100, 255]);
  assert_eq!(beside, [90, 100, 120, 255]);
  assert_eq!(last, [160, 100, 0, 255]);
  assert_eq!(nothing[3], 0);

  Ok(())
}

#[test]
fn a_stronger_glow_grows_more_opaque_and_keeps_its_hue() -> XrfResult {
  let reduce = |glow: f32| -> XrfResult<[[u8; 4]; 2]> {
    let shot: ObjectShot = ObjectShot {
      drawn: (2, 1),
      ..fit(RenderObjectCapture {
        width: 2,
        height: 1,
        supersampling: 1,
        look: RenderObjectLook {
          glow,
          ..RenderObjectLook::default()
        },
        ..capture()
      })?
    };
    // A glow covering nothing beside a surface it lies over.
    let row: [[u8; 4]; 2] = [[100, 50, 20, 0], [100, 50, 20, 255]];
    let picture: RgbaImage = ObjectPicture::reduce(
      &shot,
      RenderCapture {
        width: 2,
        height: 1,
        pixels: row.as_flattened().to_vec(),
        frame: 0,
      },
    )?;

    Ok([0, 1].map(|x| picture.get_pixel(x, 0).0))
  };
  let [faint, surface]: [[u8; 4]; 2] = reduce(1.0)?;
  let [strong, same_surface]: [[u8; 4]; 2] = reduce(2.0)?;
  let [full, _]: [[u8; 4]; 2] = reduce(8.0)?;

  assert_eq!(faint, [255, 128, 51, 100]);
  assert_eq!(strong, [255, 128, 51, 200]);
  // Past full, the brightest channel stops it rather than every channel washing out to white.
  assert_eq!(full, [255, 128, 51, 255]);
  assert_eq!(same_surface, surface, "what the glow lies over is not made stronger");

  Ok(())
}
