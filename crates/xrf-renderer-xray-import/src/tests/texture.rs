use xrf_renderer_contract::RenderTextureSequence;

use crate::texture::xray_texture_sequence_import::XrayTextureSequenceImport;

#[test]
fn imports_a_frame_list_with_the_archive_s_line_endings() {
  // `textures\artifact\artifact_anim_dist.seq`, cut to three frames.
  let sequence: RenderTextureSequence = XrayTextureSequenceImport::import(
    "21\r\nartifact\\artifact_anim_dist_01\r\nartifact\\artifact_anim_dist_02\r\nartifact\\artifact_anim_dist_03",
  )
  .unwrap();

  assert_eq!(
    sequence,
    RenderTextureSequence {
      frame_ms: 47,
      is_ping_pong: false,
      frames: [
        r"artifact\artifact_anim_dist_01",
        r"artifact\artifact_anim_dist_02",
        r"artifact\artifact_anim_dist_03",
      ]
      .map(String::from)
      .into(),
    }
  );
}

#[test]
fn imports_a_cycled_list_and_skips_blank_lines_and_trims_names() {
  let sequence: RenderTextureSequence =
    XrayTextureSequenceImport::import("Cycled\n 25 fps\n\n  ui\\ui_noise_00 \n\t\nui\\ui_noise_01\n").unwrap();

  assert_eq!(
    sequence,
    RenderTextureSequence {
      frame_ms: 40,
      is_ping_pong: true,
      frames: [r"ui\ui_noise_00", r"ui\ui_noise_01"].map(String::from).into(),
    }
  );
}

#[test]
fn refuses_a_rate_the_engine_divides_by_zero_with() {
  for text in ["", "0\nframe", "fast\nframe", "-5\nframe", "1001\nframe", "cycled\n"] {
    assert!(XrayTextureSequenceImport::import(text).is_err(), "'{text}' is imported");
  }
}
