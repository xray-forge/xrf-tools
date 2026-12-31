use xrf_error::{XrfError, XrfResult};

use crate::mesh::model_vertex::ModelVertex;

fn link(weights: [f32; 4]) -> XrfResult<ModelVertex> {
  ModelVertex::new([0.0; 3], [0.0, 1.0, 0.0], [0.0; 2])?.with_links([1, 2, 3, 4], weights)
}

#[test]
fn takes_weights_a_rounding_away_from_one_and_makes_them_sum_to_it() -> XrfResult {
  let vertex: ModelVertex = link([0.6, 0.4002, -0.0002, 0.0])?;

  assert_eq!(vertex.joints, [1, 2, 0, 0]);
  assert_eq!(vertex.weights[2..], [0.0, 0.0]);
  assert!((vertex.weights.iter().sum::<f32>() - 1.0).abs() <= f32::EPSILON);

  Ok(())
}

#[test]
fn takes_a_last_weight_below_zero_when_the_others_are_rounded_to_two_decimals() -> XrfResult {
  let vertex: ModelVertex = link([0.5, 0.34, 0.17, -0.01])?;

  assert_eq!(vertex.joints, [1, 2, 3, 0]);
  assert_eq!(vertex.weights[3], 0.0);
  assert!((vertex.weights.iter().sum::<f32>() - 1.0).abs() <= f32::EPSILON);

  Ok(())
}

#[test]
fn refuses_weights_that_are_not_shares_of_one() {
  for weights in [
    [1.5, -0.5, 0.0, 0.0],
    [0.5, 0.35, 0.17, -0.02],
    [0.5, 0.0, 0.0, 0.0],
    [f32::NAN, 1.0, 0.0, 0.0],
  ] {
    let error: Option<XrfError> = link(weights).err();

    assert!(
      error.is_some_and(|it| it.to_string().contains("not shares of one")),
      "{weights:?}"
    );
  }
}
