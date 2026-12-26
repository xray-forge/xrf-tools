import {
  SCENE_RENDER_COLLISION_BIT,
  SCENE_RENDER_EDITOR_BIT,
  SCENE_RENDER_INDEX_BITS,
  SCENE_RENDER_TOOLS,
  SceneObjectId,
  SceneToolKind,
} from "@xrf/ipc/types/xrf-editor-levels";
import { Maybe, Nullable } from "@xrf/types";

/**
 * Largest object index in a render id, and the mask of the index bits.
 */
const INDEX_MASK: number = 2 ** SCENE_RENDER_INDEX_BITS - 1;

/**
 * Multiplier that places the tool number above the index bits.
 */
const TOOL_SCALE: number = 2 ** SCENE_RENDER_INDEX_BITS;

/**
 * Bits above the tool number that mark an object's other models, highest first.
 */
const PART_BITS: ReadonlyArray<number> = [SCENE_RENDER_COLLISION_BIT, SCENE_RENDER_EDITOR_BIT];

/**
 * Returns the render id of a scene object: its tool number above its index, as the backend's `SceneRenderId`.
 *
 * @returns The id, or null for an unknown tool or an index too large for an id.
 */
export function toSceneRenderId(object: SceneObjectId): Nullable<number> {
  const place: number = SCENE_RENDER_TOOLS.indexOf(object.tool);

  return place >= 0 && object.index >= 0 && object.index <= INDEX_MASK ? place * TOOL_SCALE + object.index : null;
}

/**
 * Returns the render ids of scene objects in ascending order, which the renderer's search needs.
 */
export function toSceneRenderIds(objects: ReadonlyArray<SceneObjectId>): Array<number> {
  return objects
    .map(toSceneRenderId)
    .filter((id: Nullable<number>): id is number => id !== null)
    .sort((first: number, second: number) => first - second);
}

/**
 * Returns the render ids of every model of the scene objects, in ascending order.
 *
 * Each object gives its own id and the ids with the collision and editor-only bits; an id without a model has no
 * effect.
 */
export function toSceneRenderModelIds(objects: ReadonlyArray<SceneObjectId>): Array<number> {
  return toSceneRenderIds(objects)
    .flatMap((id: number) => [id, ...PART_BITS.map((bit: number) => id + bit)])
    .sort((first: number, second: number) => first - second);
}

/**
 * Returns the scene object of a picked render id, from any of its models or its helper.
 *
 * @returns The object, or null when the id matches no tool.
 */
export function toSceneRenderObject(id: number): Nullable<SceneObjectId> {
  const own: number = PART_BITS.reduce(
    (stripped: number, bit: number) => (stripped >= bit ? stripped - bit : stripped),
    id
  );
  const tool: Maybe<SceneToolKind> = own >= 0 ? SCENE_RENDER_TOOLS[Math.floor(own / TOOL_SCALE)] : undefined;

  return tool === undefined ? null : { index: own % TOOL_SCALE, tool };
}
