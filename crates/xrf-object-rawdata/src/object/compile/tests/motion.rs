use xrf_animation_envelope::AnimationEnvelope;
use xrf_editable_object::{EditableBoneMotion, EditableMotion, EditableObjectFile};
use xrf_error::XrfResult;
use xrf_math::{Quaternion, Vector3d};
use xrf_ogf::{OgfFile, OgfModelType};
use xrf_skeleton::{SkeletonBoneMotion, SkeletonMotionBank, SkeletonMotionPayload};

use crate::object::compile::motion::motion_keys::MotionKeys;
use crate::object::compile::object_compile_options::ObjectCompileOptions;
use crate::object::compile::packing_method::PackingMethod;
use crate::object::compile::tests::ogf::{authored, compile};
use crate::object::decompile::object_decompile::ObjectDecompile;
use crate::object::decompile::object_decompiler::ObjectDecompiler;
use crate::object::decompile::object_inference::ObjectInference;
use crate::object::verify::object_verifier::ObjectVerifier;

const EDITOR: MotionKeys = MotionKeys::new(PackingMethod::ActorEditor);

fn run(rotations: &[[i16; 4]], translations: &[Vector3d]) -> XrfResult<(u8, SkeletonBoneMotion)> {
  run_of(&EDITOR, rotations, translations)
}

fn run_of(
  packing: &MotionKeys,
  rotations: &[[i16; 4]],
  translations: &[Vector3d],
) -> XrfResult<(u8, SkeletonBoneMotion)> {
  let mut keys: Vec<u8> = Vec::new();

  packing.write(&mut keys, rotations, translations)?;

  let flags: u8 = keys[0];
  let motion: SkeletonMotionPayload = SkeletonMotionPayload {
    label: String::from("test"),
    count: translations.len() as u32,
    keys,
  };

  Ok((flags, motion.decode_bone_motions(1)?.remove(0)))
}

fn along_x(values: &[f32]) -> Vec<Vector3d> {
  values.iter().map(|x| Vector3d::new(*x, 2.0, -1.0)).collect()
}

#[test]
fn holds_a_still_bone_in_one_rotation_and_its_mean_position() -> XrfResult {
  let rotation: [i16; 4] = EDITOR.quantize_rotation(&Quaternion::IDENTITY);
  // Within a millimetre of the mean on every axis, which the export takes for not moving.
  let (flags, bone): (u8, SkeletonBoneMotion) = run(&[rotation; 3], &along_x(&[0.0, 0.0004, 0.0008]))?;

  assert_eq!(flags, 1 << 1, "expect the rotation held and no translation stream");
  assert_eq!(bone.rotations, vec![Quaternion::IDENTITY]);
  assert_eq!(bone.translations.len(), 1);
  assert!((bone.translations[0].x - 0.0004).abs() < 1e-6);

  Ok(())
}

#[test]
fn quantises_a_short_move_to_8_bits_and_a_long_one_to_16() -> XrfResult {
  let rotations: [[i16; 4]; 3] = [EDITOR.quantize_rotation(&Quaternion::IDENTITY); 3];

  for (values, flags) in [([0.0, 0.5, 1.0], 1), ([0.0, 2.0, 4.0], 1 | (1 << 2))] {
    let (written, bone): (u8, SkeletonBoneMotion) = run(&rotations, &along_x(&values))?;
    let step: f32 = values[2] / 2.0 / if flags & (1 << 2) != 0 { 32767.0 } else { 127.0 };

    assert_eq!(written, flags | (1 << 1));

    for (decoded, value) in bone.translations.iter().zip(values) {
      assert!((decoded.x - value).abs() <= step, "{} against {value}", decoded.x);
      // An axis that never moves comes back exactly, whatever its keys hold.
      assert_eq!((decoded.y, decoded.z), (2.0, -1.0));
    }
  }

  Ok(())
}

fn animated(flags: u8) -> XrfResult<EditableObjectFile> {
  playing(opening(flags))
}

fn playing(motion: EditableMotion) -> XrfResult<EditableObjectFile> {
  let mut object: EditableObjectFile = authored()?;

  object.motion_references = None;
  object.embedded_motions = Some(EditableMotion::write_list(&[motion])?);

  Ok(object)
}

fn opening(flags: u8) -> EditableMotion {
  let mut rise: AnimationEnvelope = AnimationEnvelope::default();

  rise.insert_key(0.0, 0.0);
  rise.insert_key(1.0, 1.0);

  EditableMotion {
    name: String::from("open"),
    frame_start: 0,
    frame_end: 30,
    fps: 30.0,
    version: EditableMotion::CURRENT_VERSION,
    flags,
    bone_or_part: u16::MAX,
    speed: 1.0,
    accrue: 2.0,
    falloff: 2.0,
    power: 1.0,
    bones: vec![EditableBoneMotion {
      name: String::from("LID"),
      flags: 0,
      channels: [
        AnimationEnvelope::default(),
        rise,
        AnimationEnvelope::default(),
        AnimationEnvelope::default(),
        AnimationEnvelope::default(),
        AnimationEnvelope::default(),
      ],
    }],
    marks: Vec::new(),
  }
}

#[test]
fn samples_each_frame_of_the_objects_own_motion() -> XrfResult {
  let file: OgfFile = compile(&animated(EditableMotion::STOP_AT_END_FLAG)?)?;
  let bank: &SkeletonMotionBank = file.motions.as_ref().expect("Expect the object's motions");
  let payload: &SkeletonMotionPayload = &bank.motions[0].payload;
  let bones: Vec<SkeletonBoneMotion> = payload.decode_bone_motions(3)?;

  assert_eq!(file.header.model_type, OgfModelType::SkeletonAnim.to_raw());
  assert!(
    file.kinematics.is_none(),
    "expect no motion references beside the motions"
  );
  assert_eq!(
    (bank.motions.len(), payload.label.as_str(), payload.count),
    (1, "open", 31)
  );
  // `lid` rises by its name in any case; the bones the motion leaves out hold still.
  assert!((bones[1].get_translation(15).y - 0.5).abs() < 1e-3);
  assert!((bones[1].get_translation(30).y - 1.0).abs() < 1e-3);
  assert_eq!((bones[0].translations.len(), bones[2].translations.len()), (1, 1));
  assert_eq!(bank.parts.len(), 1);
  assert_eq!(bank.parts[0].name, "default");
  assert_eq!(bank.get_bones_count(), 3);
  assert_eq!(
    (
      bank.motions[0].definition.name.as_str(),
      bank.motions[0].definition.flags
    ),
    ("open", u32::from(EditableMotion::STOP_AT_END_FLAG))
  );

  Ok(())
}

#[test]
fn decompiles_its_motions_into_keys_that_compile_alike() -> XrfResult {
  let first: OgfFile = compile(&animated(EditableMotion::STOP_AT_END_FLAG)?)?;
  let decompile: ObjectDecompile = ObjectDecompiler::decompile(&first)?;
  let second: OgfFile = compile(&decompile.object)?;
  let bank = |file: &OgfFile| file.motions.clone().expect("Expect motions");
  let (bank, first_bank): (SkeletonMotionBank, SkeletonMotionBank) = (bank(&second), bank(&first));
  let definitions = |bank: &SkeletonMotionBank| bank.motions.iter().map(|it| it.definition.clone()).collect::<Vec<_>>();

  assert!(decompile.inferred.contains(&ObjectInference::MotionCurves));
  assert_eq!(bank.parts, first_bank.parts);
  assert_eq!(definitions(&bank), definitions(&first_bank));

  for (motion, other) in bank
    .motions
    .iter()
    .map(|it| &it.payload)
    .zip(first_bank.motions.iter().map(|it| &it.payload))
  {
    assert_eq!((&motion.label, motion.count), (&other.label, other.count));

    let runs: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(3)?;
    let others: Vec<SkeletonBoneMotion> = other.decode_bone_motions(3)?;

    for (run, other) in runs.iter().zip(&others) {
      for frame in 0..motion.count as usize {
        let (rotation, expected) = (run.get_rotation(frame), other.get_rotation(frame));

        // A quantised key turned to angles and back lands within a step of where it was.
        for (component, expected) in [rotation.x, rotation.y, rotation.z, rotation.w]
          .into_iter()
          .zip([expected.x, expected.y, expected.z, expected.w])
        {
          assert!(
            (component - expected).abs() * 32767.0 <= 1.0,
            "{component} against {expected}"
          );
        }

        // Quantised again as the editor does, a position truncates towards zero and may slip a step: half the metre
        // `lid` rises over 127 steps.
        let gap: f32 = run.get_translation(frame).distance(other.get_translation(frame));

        assert!(gap <= 0.5 / 127.0 + 1e-6, "frame {frame} moved {gap}");
      }
    }
  }

  Ok(())
}

#[test]
fn verifies_the_keys_of_its_motions_which_only_an_exact_compile_gives_back() -> XrfResult {
  let first: OgfFile = compile(&animated(EditableMotion::STOP_AT_END_FLAG)?)?;
  let object: EditableObjectFile = ObjectDecompiler::decompile(&first)?.object;
  let motions = |packing: PackingMethod| -> XrfResult<Vec<String>> {
    let options: ObjectCompileOptions = ObjectCompileOptions {
      packing,
      ..ObjectCompileOptions::default()
    };

    Ok(ObjectVerifier::verify(&object, &options, &first)?.motions)
  };

  assert_eq!(motions(PackingMethod::Exact)?, Vec::<String>::new());

  let cut: Vec<String> = motions(PackingMethod::ActorEditor)?;

  assert_eq!(cut.len(), 1, "{cut:?}");
  assert!(cut[0].starts_with("motion open: a bone turned "), "{cut:?}");

  Ok(())
}

#[test]
fn reads_a_motion_declaring_one_frame_fewer_than_its_keys_at_their_length() -> XrfResult {
  // As `blender-xray` writes an action starting between frames: 31 keys a run under a header of 30.
  let sampled: OgfFile = compile(&animated(EditableMotion::STOP_AT_END_FLAG)?)?;
  let declaring = |count: u32| -> XrfResult<OgfFile> {
    let mut file: OgfFile = compile(&animated(EditableMotion::STOP_AT_END_FLAG)?)?;

    file.motions.as_mut().expect("Expect motions").motions[0].payload.count = count;

    Ok(file)
  };
  let decompile: ObjectDecompile = ObjectDecompiler::decompile(&declaring(30)?)?;
  let compiled: OgfFile = compile(&decompile.object)?;

  assert!(decompile.inferred.contains(&ObjectInference::MotionLengths));
  assert_eq!(compiled.motions.expect("Expect motions").motions[0].payload.count, 31);
  assert!(
    ObjectDecompiler::decompile(&declaring(29)?).is_err(),
    "expect keys two frames longer than declared refused"
  );
  assert!(
    !ObjectDecompiler::decompile(&sampled)?
      .inferred
      .contains(&ObjectInference::MotionLengths)
  );

  Ok(())
}

#[test]
fn refuses_a_motion_moving_the_object_through_its_root() -> XrfResult {
  let error: String = compile(&animated(EditableMotion::ROOT_MOVER_FLAG)?)
    .expect_err("expect a root mover to be refused")
    .to_string();

  assert!(
    error.contains("moves the object through its root"),
    "Unexpected error: {error}"
  );

  Ok(())
}

#[test]
fn refuses_by_name_a_frame_range_whose_keys_no_real_motion_needs_before_allocating_them() -> XrfResult {
  // Within the format's 24-bit frame count, but 50 million keys over the object's three bones.
  let motion: EditableMotion = EditableMotion {
    frame_end: (1 << 24) - 2,
    ..opening(EditableMotion::STOP_AT_END_FLAG)
  };
  let error: String = compile(&playing(motion)?)
    .expect_err("expect a range of gigabytes of keys refused")
    .to_string();

  assert!(
    error.contains("Motion 'open'") && error.contains("past the 16777216 a motion compiles to"),
    "Unexpected error: {error}"
  );

  Ok(())
}

#[test]
fn refuses_a_frame_range_or_rate_that_times_no_motion_before_sampling() -> XrfResult {
  for (frame_end, fps, reason) in [
    (i32::MAX, 30.0, "a range past the engine's 24-bit frame count"),
    (30, 0.0, "no frames a second"),
    (30, f32::NAN, "a rate that is not a number"),
  ] {
    let motion: EditableMotion = EditableMotion {
      frame_end,
      fps,
      ..opening(EditableMotion::STOP_AT_END_FLAG)
    };

    assert!(compile(&playing(motion)?).is_err(), "a motion with {reason} compiled");
  }

  Ok(())
}

// `motions_value::load` pairs definition `n` with payload `n`, whatever the definition's `motion` field says; an edit that
// leaves the fields alone, as the bank's do when they never matched the ordinals, must not swap the motions' names.
#[test]
fn decompiles_each_motion_with_the_definition_at_its_place() -> XrfResult {
  let mut closing: EditableMotion = opening(0);

  closing.name = String::from("close");

  let mut object: EditableObjectFile = authored()?;

  object.motion_references = None;
  object.embedded_motions = Some(EditableMotion::write_list(&[opening(0), closing])?);

  let mut file: OgfFile = compile(&object)?;
  let bank: &mut SkeletonMotionBank = file.motions.as_mut().expect("Expect motions");

  bank.motions[0].definition.motion = 1;
  bank.motions[1].definition.motion = 0;

  let names: Vec<String> = ObjectDecompiler::decompile(&file)?
    .object
    .get_embedded_motions()?
    .into_iter()
    .map(|motion| motion.name)
    .collect();

  assert_eq!(names, ["open", "close"]);

  Ok(())
}

#[test]
fn keeps_every_position_of_an_exact_compile_in_the_fewest_bits_that_hold_it() -> XrfResult {
  let exact: MotionKeys = MotionKeys::new(PackingMethod::Exact);
  let rotations: [[i16; 4]; 4] = [exact.quantize_rotation(&Quaternion::IDENTITY); 4];
  // What 8 bit keys over 1.3 metres to either side decode to, and the same with the last key one step short of the end,
  // whose range gives 8 bits other steps.
  let step: f32 = 1.3 / 127.0;
  let stored = |keys: [f32; 4]| along_x(&keys.map(|key| key * step + 0.2));

  for (keys, flags) in [
    ([-127.0, -35.0, 91.0, 127.0], 1),
    ([-127.0, -35.0, 91.0, 126.0], 1 | (1 << 2)),
  ] {
    let positions: Vec<Vector3d> = stored(keys);
    let (written, bone): (u8, SkeletonBoneMotion) = run_of(&exact, &rotations, &positions)?;

    assert_eq!(written, flags | (1 << 1), "{keys:?}");

    for (decoded, position) in bone.translations.iter().zip(&positions) {
      assert!(decoded.distance(position) <= 3e-5, "{decoded:?} against {position:?}");
    }
  }

  // Half a millimetre is a move here, which the editor's export holds still.
  let (written, bone): (u8, SkeletonBoneMotion) = run_of(&exact, &rotations[..2], &along_x(&[0.0, 0.0005]))?;

  assert_eq!(written, 1 | (1 << 1));
  assert!((bone.translations[1].x - 0.0005).abs() < 1e-6);

  Ok(())
}
