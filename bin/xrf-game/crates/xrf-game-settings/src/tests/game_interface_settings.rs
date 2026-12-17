use crate::game_interface_settings::GameInterfaceSettings;

#[test]
fn a_picture_has_no_more_pixels_than_the_screen_shows() {
  let capped = |item_picture_density: Option<u32>| GameInterfaceSettings {
    item_picture_density,
    ..GameInterfaceSettings::default()
  };

  assert_eq!(capped(None).get_item_density(96), 96);
  assert_eq!(capped(Some(50)).get_item_density(96), 50);
  assert_eq!(capped(Some(200)).get_item_density(96), 96);
}
