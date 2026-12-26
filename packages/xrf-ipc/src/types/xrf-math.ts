// Auto-generated rust bindings. Do not edit it manually.

/** Axis-aligned box, the engine's `Fbox`: its lowest and highest corners. */
export type Aabb = {
  min: Vector3d;
  max: Vector3d;
};

/**
 * Affine transform, an `Fmatrix` without its fourth column as `NET_Packet::w_matrix` writes it.
 *
 * Row major: the axis rows `i`, `j` and `k`, then the translation `c`. The dropped column is always `0, 0, 0, 1`.
 */
export type Affine3d = {
  /** Row `i`, the image of the x axis. */
  xAxis: Vector3d;
  /** Row `j`, the image of the y axis. */
  yAxis: Vector3d;
  /** Row `k`, the image of the z axis. */
  zAxis: Vector3d;
  /** Row `c`. */
  translation: Vector3d;
};

/**
 * Rectangle by its top left corner and size, where the engine's `_rect<T>` keeps two corners.
 *
 * It is `f32` by default, as `Frect`, or whole units such as pixels or grid cells.
 */
export type Rect<T = number | null> = {
  x: T;
  y: T;
  width: T;
  height: T;
};

/** Sphere, the engine's `Fsphere`: centre `P` and radius `R`. */
export type Sphere = {
  center: Vector3d;
  radius: number | null;
};

/** Two-component vector, the engine's `Fvector2`, in `f32` (the default) or `f64`; only `f32` is stored. */
export type Vector2d<T = number | null> = {
  x: T;
  y: T;
};

/**
 * Three-component vector, the engine's `Fvector`, in `f32` (the default) or `f64`.
 *
 * Only `f32` has a stored form and the engine's bit-exact routines.
 */
export type Vector3d<T = number | null> = {
  x: T;
  y: T;
  z: T;
};
