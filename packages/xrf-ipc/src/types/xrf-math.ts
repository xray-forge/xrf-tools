// Auto-generated rust bindings. Do not edit it manually.

/** An axis-aligned box, the engine's `Fbox`: its lowest and highest corner. */
export type Aabb = {
  min: Vector3d;
  max: Vector3d;
};

/**
 * An `Fmatrix` without its fourth column, as `NET_Packet::w_matrix` writes it: axis rows `i`, `j` and `k`, then the
 * translation `c`. Reading one back fixes the dropped column at `0, 0, 0, 1`.
 */
export type Affine3d = {
  /** `i`, where the transform takes the x axis. */
  xAxis: Vector3d;
  /** `j`. */
  yAxis: Vector3d;
  /** `k`. */
  zAxis: Vector3d;
  /** `c`. */
  translation: Vector3d;
};

/**
 * A rectangle by its top left corner and size, the engine's `_rect<T>`, which keeps two corners instead: `Frect` in
 * `f32` (the default), or whole units as pixels of an image and cells of a grid.
 */
export type Rect<T = number | null> = {
  x: T;
  y: T;
  width: T;
  height: T;
};

/** A sphere, the engine's `Fsphere`: its centre, `P`, and radius, `R`. */
export type Sphere = {
  center: Vector3d;
  radius: number | null;
};

/**
 * Two named components, the engine's `Fvector2`: a texture coordinate, a sprite's size on its sheet. In `f32` (the
 * default) or `f64`; the stored form is `f32`'s alone.
 */
export type Vector2d<T = number | null> = {
  x: T;
  y: T;
};

/**
 * Three named components, the engine's `Fvector`, in `f32` (the default) or `f64`. The stored form and the engine's
 * bit-exact routines are `f32`'s alone.
 */
export type Vector3d<T = number | null> = {
  x: T;
  y: T;
  z: T;
};
