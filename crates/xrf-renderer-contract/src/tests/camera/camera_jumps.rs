use crate::camera::camera_jump::CameraJump;
use crate::camera::camera_jumps::CameraJumps;

/// A reader hears the strongest jump made since it last read, however many it skipped, and none where nothing jumped.
#[test]
fn tells_the_strongest_jump_since_a_read_however_many_were_skipped() {
  let mut jumps: CameraJumps = CameraJumps::default();
  let read: CameraJumps = jumps;

  assert_eq!(jumps.find_since(&read), None);

  jumps.count(CameraJump::Snap);
  jumps.count(CameraJump::Snap);
  assert_eq!(jumps.find_since(&read), Some(CameraJump::Snap));

  let snapped: CameraJumps = jumps;

  jumps.count(CameraJump::Cut);
  jumps.count(CameraJump::Snap);
  assert_eq!(jumps.find_since(&read), Some(CameraJump::Cut));
  assert_eq!(jumps.find_since(&snapped), Some(CameraJump::Cut));
  assert_eq!(
    jumps,
    CameraJumps {
      count: 4,
      cuts: 1,
      declared: 0,
      is_complete: false,
    }
  );
  assert_eq!(CameraJump::Snap.max(CameraJump::Cut), CameraJump::Cut);
}
