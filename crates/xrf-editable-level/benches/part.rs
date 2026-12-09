//! What reading, typing and writing a scene's text part costs, over a part made here.
//!
//! The part is a `scene_object.part` placing 12,000 library objects, about an outdoor level's static placements, each
//! with its own transform and one of a few hundred references.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_editable_level::{
  EditableCustomObject, EditableLevelGuid, EditableObjectPart, EditableObjectTransform, EditableSceneObject,
  EditableTextPart,
};
use xrf_math::Vector3d;

/// Objects the part places.
const OBJECTS: u32 = 12_000;

fn object(index: u32) -> EditableSceneObject {
  let at: f32 = index as f32;

  EditableSceneObject {
    object: EditableCustomObject::new(
      format!("stol_4_{index:04}"),
      EditableObjectTransform {
        position: Vector3d::new(at * 0.37, (at * 0.013).sin() * 5.0, at * -0.21),
        rotation: Vector3d::new(0.0, at * 0.017, 0.0),
        scale: Vector3d::new(1.0, 1.0, 1.0),
      },
    ),
    reference: format!("statics\\props\\prop_{}", index % 300),
    flags: 0,
  }
}

fn part() -> EditableObjectPart<EditableSceneObject> {
  EditableObjectPart::new(
    EditableLevelGuid {
      g0: 0x78e5_5023_10b1_426f,
      g1: 0x9247_bb68_0e5f_e0b7,
    },
    (0..OBJECTS).map(object).collect(),
  )
}

fn bench_part(criterion: &mut Criterion) {
  let typed: EditableObjectPart<EditableSceneObject> = part();
  let text: EditableTextPart = typed.to_text_part().expect("a text part");
  let bytes: Vec<u8> = text.write_to_bytes().expect("written text");
  let read: EditableTextPart = EditableTextPart::read_from_bytes(&bytes).expect("a readable part");

  assert_eq!(
    EditableObjectPart::<EditableSceneObject>::read_from_text_part(&read)
      .expect("typed objects")
      .objects
      .len(),
    OBJECTS as usize,
    "every object to come back"
  );

  let mut group = criterion.benchmark_group("part");

  group.throughput(Throughput::Elements(u64::from(OBJECTS)));
  group.bench_function("read", |bencher| {
    bencher.iter(|| black_box(EditableTextPart::read_from_bytes(black_box(&bytes)).expect("a readable part")));
  });
  group.bench_function("objects", |bencher| {
    bencher.iter(|| {
      black_box(
        EditableObjectPart::<EditableSceneObject>::read_from_text_part(black_box(&read)).expect("typed objects"),
      )
    });
  });
  group.bench_function("list", |bencher| {
    bencher.iter(|| black_box(black_box(&read).get_objects().expect("the objects").len()));
  });
  group.bench_function("to_text", |bencher| {
    bencher.iter(|| black_box(black_box(&typed).to_text_part().expect("a text part")));
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(black_box(&text).write_to_bytes().expect("written text").len()));
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_part
}
criterion_main!(benches);
