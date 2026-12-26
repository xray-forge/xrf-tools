import { ELevelObjectShape, LevelObject, LevelObjectShape } from "@xrf/ipc/types/xrf-level-presentation";
import { Vector3d } from "@xrf/ipc/types/xrf-math";
import { VisualTransform } from "@xrf/ipc/types/xrf-visual";
import { IPoint3, toPoint3, toXraySpace } from "@xrf/math";
import { Nullable } from "@xrf/types";

/**
 * Radius in metres of an object without a measurable extent.
 */
const UNREAD_RADIUS: number = 1;

/**
 * Sphere in renderer space.
 */
export interface ILevelObjectSphere {
  center: IPoint3;
  radius: number;
}

/**
 * Transforms a point from an object's space to renderer space.
 */
function toWorldPoint(transform: VisualTransform, point: IPoint3): IPoint3 {
  const [c, i, j, k] = [transform.c, transform.i, transform.j, transform.k].map(toPoint3) as [
    IPoint3,
    IPoint3,
    IPoint3,
    IPoint3,
  ];

  return {
    x: c.x + i.x * point.x + j.x * point.y + k.x * point.z,
    y: c.y + i.y * point.x + j.y * point.y + k.y * point.z,
    z: c.z + i.z * point.x + j.z * point.y + k.z * point.z,
  };
}

/**
 * Returns the sphere around the bounding box of several spheres, as `Fbox::getsphere` does.
 *
 * @param spheres - Spheres to enclose; a point has a radius of zero.
 * @returns The sphere, or null for an empty list.
 */
function toSphereAboutBox(spheres: ReadonlyArray<ILevelObjectSphere>): Nullable<ILevelObjectSphere> {
  if (!spheres.length) {
    return null;
  }

  const axes: Array<"x" | "y" | "z"> = ["x", "y", "z"];
  const [low, high] = [-1, 1].map((side: number) =>
    axes.map((axis: "x" | "y" | "z") =>
      side < 0
        ? Math.min(...spheres.map((sphere: ILevelObjectSphere) => sphere.center[axis] - sphere.radius))
        : Math.max(...spheres.map((sphere: ILevelObjectSphere) => sphere.center[axis] + sphere.radius))
    )
  ) as [Array<number>, Array<number>];
  const [x, y, z] = axes.map((_, axis: number) => ((low[axis] as number) + (high[axis] as number)) / 2) as [
    number,
    number,
    number,
  ];

  return {
    center: { x, y, z },
    radius: Math.hypot((high[0] as number) - x, (high[1] as number) - y, (high[2] as number) - z),
  };
}

/**
 * Converts a volume shape to spheres in renderer space.
 *
 * @param transform - Transform of the volume, in renderer space.
 * @param shape - Shape in the volume's own space.
 * @returns The sphere itself, or the eight corners of a box as points.
 */
function toShapeSpheres(transform: VisualTransform, shape: LevelObjectShape): Array<ILevelObjectSphere> {
  if (shape.kind === ELevelObjectShape.SPHERE) {
    return [{ center: toWorldPoint(transform, toPoint3(shape.center)), radius: shape.radius ?? 0 }];
  }

  const [i, j, k] = shape.axes.map(toPoint3) as [IPoint3, IPoint3, IPoint3];
  const center: IPoint3 = toPoint3(shape.center);

  // Corners of the unit cube, transformed by the box's axes and the object's transform.
  return Array.from({ length: 8 }, (_, corner: number) => {
    const [x, y, z] = [corner & 1, (corner >> 1) & 1, (corner >> 2) & 1].map((bit: number) => bit - 0.5) as [
      number,
      number,
      number,
    ];

    return {
      center: toWorldPoint(transform, {
        x: center.x + i.x * x + j.x * y + k.x * z,
        y: center.y + i.y * x + j.y * y + k.y * z,
        z: center.z + i.z * x + j.z * y + k.z * z,
      }),
      radius: 0,
    };
  });
}

/**
 * Returns the sphere a level object spans.
 *
 * It uses the first available of the drawn model, the box around the volume's or placement's shapes, the box around the
 * patrol path's points, and a metre around the position. Shapes are measured as `CCF_Shape::ComputeBounds` does.
 *
 * @param object - Level object.
 * @param drawn - Model sphere from the renderer, as centre and radius in renderer space, or null for an object not
 *   drawn.
 * @returns The sphere, in renderer space.
 */
export function toLevelObjectSphere(
  object: LevelObject,
  drawn: Nullable<readonly [number, number, number, number]>
): ILevelObjectSphere {
  if (drawn) {
    return { center: { x: drawn[0], y: drawn[1], z: drawn[2] }, radius: drawn[3] || UNREAD_RADIUS };
  }

  const shapes: ReadonlyArray<LevelObjectShape> = object.volume?.shapes ?? object.placement?.shapes ?? [];
  const spanned: Array<ILevelObjectSphere> = shapes.length
    ? shapes.flatMap((shape: LevelObjectShape) => toShapeSpheres(object.transform, shape))
    : (object.patrol?.points ?? []).map((point: Vector3d) => ({ center: toPoint3(point), radius: 0 }));
  const sphere: Nullable<ILevelObjectSphere> = toSphereAboutBox(spanned);

  return sphere && sphere.radius > 0 ? sphere : { center: toPoint3(object.transform.c), radius: UNREAD_RADIUS };
}

/**
 * Returns a sphere that encloses the spheres of several objects, or null for an empty list.
 */
export function toLevelObjectsSphere(spheres: ReadonlyArray<ILevelObjectSphere>): Nullable<ILevelObjectSphere> {
  return spheres.length === 1 ? (spheres[0] as ILevelObjectSphere) : toSphereAboutBox(spheres);
}

/**
 * Returns an object's position in the engine's coordinates.
 */
export function toLevelObjectPosition(transform: VisualTransform): IPoint3 {
  return toXraySpace(toPoint3(transform.c));
}
