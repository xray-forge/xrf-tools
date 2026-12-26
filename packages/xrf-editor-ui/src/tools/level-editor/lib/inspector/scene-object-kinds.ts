import {
  ESceneObjectProperties,
  ESceneSpawnKind,
  SceneObjectProperties,
  SceneSpawnKind,
} from "@xrf/ipc/types/xrf-editor-levels";

/**
 * Properties of one kind of scene object, beyond its name and transform.
 */
export type TSceneObjectPropertiesOf<K extends ESceneObjectProperties> = Extract<
  SceneObjectProperties,
  { kind: `${K}` }
>;

/**
 * Properties of one kind of spawn point.
 */
export type TSceneSpawnKindOf<K extends ESceneSpawnKind> = Extract<SceneSpawnKind, { kind: `${K}` }>;
