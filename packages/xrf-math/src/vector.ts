/**
 * Three components, in the space the caller uses.
 */
export type TVector3 = readonly [number, number, number];

/**
 * Adds two vectors.
 */
export function addVectors(a: TVector3, b: TVector3): [number, number, number] {
  return [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
}

/**
 * Multiplies a vector by a number.
 */
export function scaleVector(vector: TVector3, by: number): [number, number, number] {
  return [vector[0] * by, vector[1] * by, vector[2] * by];
}

/**
 * Scales a vector to length one, leaving a zero vector unchanged.
 */
export function normalise(vector: TVector3): [number, number, number] {
  const length: number = Math.hypot(vector[0], vector[1], vector[2]) || 1;

  return [vector[0] / length, vector[1] / length, vector[2] / length];
}
