use crate::game_item_picture_settings::GameItemPictureSettings;

#[test]
fn a_picture_has_no_more_pixels_than_the_screen_shows() {
  let capped = |density: Option<u32>| GameItemPictureSettings {
    density,
    ..GameItemPictureSettings::default()
  };

  assert_eq!(capped(None).get_density(96), 96);
  assert_eq!(capped(Some(50)).get_density(96), 50);
  assert_eq!(capped(Some(200)).get_density(96), 96);
}
