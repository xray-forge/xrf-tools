use std::f32::consts::TAU;

use crate::scene::texture::height_field::HeightField;

const SIZE: usize = 64;

/// A tiling surface of a few waves across and down, in texels.
fn create_surface() -> Vec<f32> {
  (0..SIZE * SIZE)
    .map(|index| {
      let (x, y) = ((index % SIZE) as f32, (index / SIZE) as f32);

      3.0 * (TAU * x / SIZE as f32).sin() * (TAU * 2.0 * y / SIZE as f32).cos()
        + 1.5 * (TAU * 3.0 * (x + y) / SIZE as f32).sin()
    })
    .collect()
}

/// The normals of a surface `width` texels wide by its forward differences, wrapped, `y` taken with `sign`.
fn list_normals(width: usize, surface: &[f32], sign: f32) -> Vec<[f32; 3]> {
  (0..surface.len())
    .map(|index| {
      let (x, y) = (index % width, index / width);
      let across: f32 = surface[y * width + (x + 1) % width] - surface[index];
      let down: f32 = surface[(index + width) % surface.len()] - surface[index];
      let length: f32 = (across * across + down * down + 1.0).sqrt();

      [-across / length, -down * sign / length, 1.0 / length]
    })
    .collect()
}

fn get_largest_error(surface: &[f32], heights: &[f32]) -> f32 {
  let mean: f32 = surface.iter().sum::<f32>() / surface.len() as f32;

  surface
    .iter()
    .zip(heights)
    .map(|(expected, found)| (expected - mean - found).abs())
    .fold(0.0, f32::max)
}

#[test]
fn height_field_gives_back_the_surface_its_normals_were_taken_from() {
  let surface: Vec<f32> = create_surface();
  let heights: Vec<f32> = HeightField::integrate_normals(SIZE, SIZE, &list_normals(SIZE, &surface, 1.0), (0.0, 0.0));

  assert!(get_largest_error(&surface, &heights) < 1e-2);
}

// Four rows are fewer lines than are transformed together.
#[test]
fn height_field_gives_back_a_surface_wider_than_it_is_high() {
  let (width, height): (usize, usize) = (32, 4);
  let surface: Vec<f32> = (0..width * height)
    .map(|index| {
      let (x, y) = ((index % width) as f32, (index / width) as f32);

      2.0 * (TAU * 3.0 * x / width as f32).sin() + (TAU * (x / width as f32 + y / height as f32)).cos()
    })
    .collect();
  let heights: Vec<f32> =
    HeightField::integrate_normals(width, height, &list_normals(width, &surface, 1.0), (0.0, 0.0));

  assert!(get_largest_error(&surface, &heights) < 1e-2);
}

#[test]
fn height_field_reads_a_normal_map_whose_y_runs_up_the_texture() {
  let surface: Vec<f32> = create_surface();
  let heights: Vec<f32> = HeightField::integrate_normals(SIZE, SIZE, &list_normals(SIZE, &surface, -1.0), (0.0, 0.0));

  assert!(get_largest_error(&surface, &heights) < 1e-2);
}

#[test]
fn height_field_scales_heights_about_a_half_within_the_unit() {
  let unit: Vec<f32> = HeightField::normalize_heights(&create_surface());
  let mean: f32 = unit.iter().sum::<f32>() / unit.len() as f32;

  assert!((mean - 0.5).abs() < 1e-3);
  assert!(unit.iter().all(|it| (0.0..=1.0).contains(it)));
  assert!(unit.iter().any(|it| *it <= 0.01 || *it >= 0.99));
}

#[test]
fn height_field_fades_relief_broader_than_its_low_cut() {
  // One wave across and down, and eleven: the first faded nearly whole, the second all but kept.
  let broad = |index: usize| (TAU * (index % SIZE) as f32 / SIZE as f32).sin() * 4.0;
  let fine = |index: usize| (TAU * 11.0 * (index / SIZE) as f32 / SIZE as f32).sin();
  let surface: Vec<f32> = (0..SIZE * SIZE).map(|index| broad(index) + fine(index)).collect();
  let only_fine: Vec<f32> = (0..SIZE * SIZE).map(fine).collect();
  let heights: Vec<f32> = HeightField::integrate_normals(SIZE, SIZE, &list_normals(SIZE, &surface, 1.0), (8.0, 0.0));

  assert!(get_largest_error(&only_fine, &heights) < 0.25);
}

#[test]
fn height_field_fades_relief_finer_than_its_high_cut() {
  // Two waves across and twenty-four: the first all but kept, the second faded nearly whole.
  let coarse = |index: usize| (TAU * 2.0 * (index % SIZE) as f32 / SIZE as f32).sin();
  let grain = |index: usize| (TAU * 24.0 * (index / SIZE) as f32 / SIZE as f32).sin() * 0.5;
  let surface: Vec<f32> = (0..SIZE * SIZE).map(|index| coarse(index) + grain(index)).collect();
  let only_coarse: Vec<f32> = (0..SIZE * SIZE).map(coarse).collect();
  let heights: Vec<f32> = HeightField::integrate_normals(SIZE, SIZE, &list_normals(SIZE, &surface, 1.0), (0.0, 8.0));

  assert!(get_largest_error(&only_coarse, &heights) < 0.15);
}
