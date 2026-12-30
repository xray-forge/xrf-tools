use crate::rule::{SoundDirectory, SoundMask};

#[test]
fn a_mask_fits_whole_names_and_never_crosses_a_directory() {
  let fits = |mask: &str, sound: &str| SoundMask::new(mask).unwrap().matches(sound);

  assert!(fits("weapons\\ak74\\shot_*", "weapons\\ak74\\shot_1"));
  assert!(fits("weapons\\*\\shot", "weapons\\ak74\\shot"));

  assert!(!fits("weapons\\*", "weapons\\ak74\\shot"));
  assert!(!fits("weapons\\ak74\\*", "weapons\\ak74"));
  assert!(!fits("*\\shot", "shot"));
  assert!(!fits("shot_*", "a_shot_1"));
}

#[test]
fn a_mask_takes_either_slash_and_any_case() {
  let mask: SoundMask = SoundMask::new("Weapons/AK74/Shot").unwrap();

  assert_eq!(mask.as_str(), "weapons\\ak74\\shot");
  assert!(mask.is_exact());
  assert!(!SoundMask::new("weapons\\*").unwrap().is_exact());
}

#[test]
fn a_path_that_no_sound_can_have_is_refused() {
  for path in ["", "\\", ".", "weapons\\\\ak74", "weapons\\..\\ak74", "c:\\weapons"] {
    assert!(SoundMask::new(path).is_err(), "{path}");
    assert!(SoundDirectory::new(path).is_err(), "{path}");
  }

  assert_eq!(
    SoundDirectory::new("weapons\\*").unwrap_err().to_string(),
    "Invalid error: the directory 'weapons\\*' has a *, which only a list of files takes"
  );
  assert_eq!(
    SoundDirectory::new("ak?4").unwrap_err().to_string(),
    "Invalid error: the directory 'ak?4' has a ?, which no directory has"
  );
  assert_eq!(
    SoundMask::new("shot_?").unwrap_err().to_string(),
    "Invalid error: the mask 'shot_?' has a ?, which no sound has: only * stands for others"
  );
}
