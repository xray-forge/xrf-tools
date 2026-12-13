// Auto-generated rust bindings. Do not edit it manually.

import { WeatherDescriptor } from "#/types/xrf-environment";
import { RenderLoadFailure } from "#/types/xrf-renderer-contract";
import { SectorSkip } from "#/types/xrf-visual";

/** The weather's ambient effect playing near a viewport's camera. */
export type WorldAmbientEffectReport = {
  /** Its `effects.ltx` section. */
  name: string;
  /** The `particles.xr` effect or group it plays. */
  particles: string;
  /** Real time its life has left, zero while what it emitted dies out. */
  remaining: number;
};

/** Where the weather's ambient effects near a viewport's camera stand. */
export type WorldAmbientReport = {
  /** The effect playing, or none. */
  effect: WorldAmbientEffectReport | null;
  /** Whether the camera stands indoors, where none starts. */
  isIndoors: boolean;
  /** Real time until the next may start, zero once it may. */
  wait: number;
  /** How many have started since the level opened. */
  played: number;
};

/** Every `kind` the `WorldCamera` union is told apart by, so a switch or a comparison names one. */
export enum EWorldCamera {
  /** Flies free, turned by a drag and moved by the keys, as a level is walked. */
  FLY = "fly",
  /** Orbits a target, as a model or texture preview does. */
  ORBIT = "orbit",
}

/**
 * A camera a viewport is driven by, as its consumer describes it.
 *
 * Described again from the same start, a camera keeps where it has been moved and takes only the rest.
 */
export type WorldCamera =
  /** Flies free, turned by a drag and moved by the keys, as a level is walked. */
  | {
      kind: "fly";
      /** Where the camera starts, and returns to on reset. */
      position: [number | null, number | null, number | null];
      /** What it looks at from there. */
      target: [number | null, number | null, number | null];
      /** Vertical field of view, in degrees. */
      fieldOfView: number | null;
      near: number | null;
      far: number | null;
      /** Metres a second at a walk. */
      speed: number | null;
      /** Times the speed while the boost key is held. */
      boost: number | null;
      /** Radians of turn per CSS pixel dragged. */
      sensitivity: number | null;
    }
  /** Orbits a target, as a model or texture preview does. */
  | {
      kind: "orbit";
      /** Where the camera starts, and returns to on reset. */
      position: [number | null, number | null, number | null];
      /** What the camera looks at and turns around. */
      target: [number | null, number | null, number | null];
      /** Vertical field of view, in degrees. */
      fieldOfView: number | null;
      near: number | null;
      far: number | null;
    };

/** Every `kind` the `WorldCameraCommand` union is told apart by, so a switch or a comparison names one. */
export enum EWorldCameraCommand {
  /** Back to where the camera started. */
  RESET = "reset",
  /** Towards the target or away from it, by a multiplier on the distance: above one moves away. */
  DOLLY = "dolly",
}

/** What a consumer can ask of the camera it described. */
export type WorldCameraCommand =
  /** Back to where the camera started. */
  | { kind: "reset" }
  /** Towards the target or away from it, by a multiplier on the distance: above one moves away. */
  | { kind: "dolly"; step: number | null };

/** Where a camera is and the point it looks at. */
export type WorldCameraPose = {
  position: [number | null, number | null, number | null];
  target: [number | null, number | null, number | null];
};

/** Why a drag over a viewport ended. */
export enum EWorldDragEndReason {
  /** The button was let go. */
  RELEASED = "released",
  /** Something took the drag away: Escape, another window, a lost pointer; an edit drag reverts on it. */
  CANCELLED = "cancelled",
}

/** Every `EWorldDragEndReason` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldDragEndReason = `${EWorldDragEndReason}`;

/** The mouse buttons a drag holds, by their `PointerEvent` roles: a left-handed mouse swaps the two sides. */
export type WorldInputButtons = {
  /** The main button, usually the left. */
  main: boolean;
  /** The secondary button, usually the right. */
  secondary: boolean;
  /** The auxiliary button, usually the wheel's press. */
  auxiliary: boolean;
};

/** Every `kind` the `WorldInputEvent` union is told apart by, so a switch or a comparison names one. */
export enum EWorldInputEvent {
  /** A drag began: the main button alone once its press travelled past a click, any other as it went down. */
  DRAG_START = "dragStart",
  /** Another button went down during the drag, or one of those it holds was let go while another stays held. */
  DRAG_BUTTONS = "dragButtons",
  /** How far the drag moved since its last move: CSS pixels, or the mouse's own counts while the pointer is locked. */
  DRAG_MOVE = "dragMove",
  /** The drag is over: its last button was let go, or it was taken away. */
  DRAG_END = "dragEnd",
  /** Where the pointer rests while nothing drags, in CSS pixels from the viewport element's top left corner. */
  HOVER = "hover",
  /** The wheel turned, as `WheelEvent` measures it. */
  WHEEL = "wheel",
  /** A key went down; `code` is `KeyboardEvent.code`, the key's place, so `W` is `W` on azerty too. */
  KEY_DOWN = "keyDown",
  /** A key went up. */
  KEY_UP = "keyUp",
  /** The secondary button, let go without dragging, asked for a menu, which the page withholds. */
  CONTEXT_MENU = "contextMenu",
  /** Nothing heard held is held now: the viewport lost focus, or lost the pointer lock and the key-ups with it. */
  RELEASE_ALL = "releaseAll",
}

/** What the person does over a viewport: the drags its page told from clicks, the hover, the wheel and the keys. */
export type WorldInputEvent =
  /** A drag began: the main button alone once its press travelled past a click, any other as it went down. */
  | { kind: "dragStart"; buttons: WorldInputButtons; modifiers: WorldInputModifiers }
  /** Another button went down during the drag, or one of those it holds was let go while another stays held. */
  | { kind: "dragButtons"; buttons: WorldInputButtons }
  /** How far the drag moved since its last move: CSS pixels, or the mouse's own counts while the pointer is locked. */
  | { kind: "dragMove"; dx: number | null; dy: number | null }
  /** The drag is over: its last button was let go, or it was taken away. */
  | { kind: "dragEnd"; reason: WorldDragEndReason }
  /** Where the pointer rests while nothing drags, in CSS pixels from the viewport element's top left corner. */
  | { kind: "hover"; x: number | null; y: number | null }
  /** The wheel turned, as `WheelEvent` measures it. */
  | { kind: "wheel"; deltaX: number | null; deltaY: number | null; deltaMode: number }
  /** A key went down; `code` is `KeyboardEvent.code`, the key's place, so `W` is `W` on azerty too. */
  | { kind: "keyDown"; code: string }
  /** A key went up. */
  | { kind: "keyUp"; code: string }
  /** The secondary button, let go without dragging, asked for a menu, which the page withholds. */
  | { kind: "contextMenu" }
  /** Nothing heard held is held now: the viewport lost focus, or lost the pointer lock and the key-ups with it. */
  | { kind: "releaseAll" };

/** The modifier keys held as a drag's press went down. */
export type WorldInputModifiers = {
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
};

/**
 * What a viewport's level could not draw the way the level asked: drawables left out of the sectors resident, sectors
 * that could not be read, and spawned models that could not be.
 */
export type WorldLevelFindings = {
  skipped: Array<WorldSectorSkip>;
  sectors: Array<RenderLoadFailure>;
  models: Array<RenderLoadFailure>;
};

/** How a viewport's skinned models stand: a frame of a motion of theirs, or their bind pose, and the bones collapsed. */
export type WorldModelPose = {
  /** The motion, by its name, or none for the bind pose. */
  motion: string | null;
  /** Which of its frames; one outside it shows the bind pose. */
  frame: number;
  /** Bones collapsed to nothing, by index, each one's descendants among them. */
  hiddenBones: Array<number>;
};

/** Every `kind` the `WorldMusicCommand` union is told apart by, so a switch or a comparison names one. */
export enum EWorldMusicCommand {
  /** Back to the game's schedule: a track played by hand stops, and the next is picked as the game would. */
  SCHEDULE = "schedule",
  /** Plays one track by its entry's name from its start, and again each time it ends, until the schedule is asked back. */
  PLAY = "play",
  /** Plays the track playing from `position` milliseconds in. */
  SEEK = "seek",
}

/** What a viewer asks of a level's music. */
export type WorldMusicCommand =
  /** Back to the game's schedule: a track played by hand stops, and the next is picked as the game would. */
  | { kind: "schedule" }
  /** Plays one track by its entry's name from its start, and again each time it ends, until the schedule is asked back. */
  | { kind: "play"; track: string }
  /** Plays the track playing from `position` milliseconds in. */
  | { kind: "seek"; position: number };

/** A drawable of a level's sector the packer left out, and why. */
export type WorldSectorSkip = {
  sector: number;
  skip: SectorSkip;
};

/**
 * How the host's acoustics shape a scene's sound: whether they run or the scene plays dry and why, the walls they
 * trace, and the reverb they hear around the listener.
 */
export type WorldSoundAcousticsReport = {
  /** Why the scene plays dry, placed by distance and panning alone; none while the acoustics run. */
  failure: string | null;
  /** The triangles the acoustics trace, none while the level's walls are built or where there are none. */
  triangles: number | null;
  /** Why the walls shape nothing though the acoustics run. */
  geometryFailure: string | null;
  /** The listener's reverb, each band's decay time in seconds (below 800 Hz, to 8 kHz, above). */
  reverbTimes: [number | null, number | null, number | null];
  /** How long the walls took to read and build, in milliseconds. */
  buildMs: number | null;
  /** How long the last simulation of the sounds' ways through the walls took, in milliseconds. */
  directMs: number | null;
  /** How long the last simulation of the reverb took, in milliseconds. */
  reflectionsMs: number | null;
};

/** The volumes a level's sounds are heard at, which the viewer switches each on or off. */
export enum EWorldSoundCategory {
  MUSIC = "music",
  /** Static sounds, the weather's channels, rain, thunder and ambient effects. */
  AMBIENCE = "ambience",
  /** Sounds at the world's objects: anomalies and campfires. */
  WORLD = "world",
}

/** Every `EWorldSoundCategory` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldSoundCategory = `${EWorldSoundCategory}`;

/** One sound channel of the ambient playing and how long until its next sound. */
export type WorldSoundChannelReport = {
  /** The `sound_channels.ltx` section. */
  channel: string;
  /** Level time until its next sound. */
  wait: number;
};

/** A sound a scene could not play, and why: its file is missing, it cannot be decoded, or no voice was left for it. */
export type WorldSoundFinding = {
  /** The sound's reference. */
  sound: string;
  /** What would have played it, none where the audio refused it by its sound alone. */
  kind: WorldSoundKind | null;
  reason: string;
};

/** What plays a sound in a level. */
export enum EWorldSoundKind {
  /** One of the level's static sounds, `level.snd_static`. */
  STATIC = "static",
  /** One of the level's music tracks. */
  MUSIC = "music",
  /** A sound channel of the weather's ambient, around the camera. */
  CHANNEL = "channel",
  /** The sound an ambient effect plays where it starts. */
  AMBIENT_EFFECT = "ambientEffect",
  /** The rain's loop. */
  RAIN = "rain",
  /** A thunderbolt's strike. */
  THUNDER = "thunder",
  /** A zone's `idle_sound`, looped while its idle plays. */
  ANOMALY = "anomaly",
  /** A campfire's idle sound while lit, or its `disabled_sound` while out. */
  CAMPFIRE = "campfire",
  /** Host actor footstep, from its material pair with the ground (`StepSounds`). */
  FOOTSTEP = "footstep",
  /** A body striking a material, from its material pair's collide sounds, such as a hard landing. */
  IMPACT = "impact",
  /** A firearm drawn, fired, reloaded or switched, from its section's `snd_*` sounds. */
  WEAPON = "weapon",
  /** An item used, from its section's `use_sound`. */
  ITEM = "item",
}

/** Every `EWorldSoundKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldSoundKind = `${EWorldSoundKind}`;

/**
 * Where a level's music stands: the track playing, how far into it and how long it is, or how long until the next is
 * picked, and whether a track was chosen by hand.
 */
export type WorldSoundMusicReport = {
  /** The track playing, by its entry's name, none between tracks. */
  track: string | null;
  /** How far it has played. */
  position: number;
  /** How long it plays, nought between tracks. */
  length: number;
  /** Level time until the next pick, zero while a track plays. */
  wait: number;
  /** The track played by hand in place of the schedule, none while the schedule picks. */
  chosen: string | null;
  /** Every track the level has, by name, sorted. */
  tracks: Array<string>;
};

/**
 * What a viewport's scene plays and why: each sound and how it is heard, the music, the ambient's channels, and what
 * could not play. The world fills what it schedules; the host's audio fills the gains and its own findings.
 */
export type WorldSoundReport = {
  /** Whether the scene is heard: its viewport, or another showing it, is the one listening. */
  isAudible: boolean;
  /** Where it is heard from, in engine space. */
  listener: [number | null, number | null, number | null];
  /** Game time of day the schedules read, in milliseconds. */
  gameTime: number;
  voices: Array<WorldSoundVoiceReport>;
  music: WorldSoundMusicReport | null;
  /** The ambient whose channels play, none while the weather names none. */
  ambient: string | null;
  channels: Array<WorldSoundChannelReport>;
  /** The sounds it could not play, and why. */
  findings: Array<WorldSoundFinding>;
  /** Voices realized on the device, and the engine's targets for them. */
  realVoices: number;
  targets: number;
  /** The mixer's share of the device's period, as last measured. */
  mixerLoad: number | null;
  /** How the host's acoustics shape the scene, none until the audio has taken it. */
  acoustics: WorldSoundAcousticsReport | null;
};

/**
 * What of a viewport's level is heard while it listens: its sound at all, and each category. A sound switched off is
 * silent and its schedule runs on.
 */
export type WorldSoundToggles = {
  isHeard: boolean;
  isMusic: boolean;
  isAmbience: boolean;
  isWorld: boolean;
};

/** One sound a scene plays and how it is heard. */
export type WorldSoundVoiceReport = {
  /** The emitter's id, stable while the same play goes on. */
  id: number | null;
  /** The sound's reference. */
  sound: string;
  kind: WorldSoundKind;
  category: WorldSoundCategory;
  /** The level object it plays for, by the id its helper carries; none for a sound of no object. */
  object: number | null;
  /** In engine space; from the listener for a 2D sound. */
  position: [number | null, number | null, number | null];
  is2d: boolean;
  /** Metres from the listener; none for a 2D sound. */
  distance: number | null;
  /** Its linear gain after its volume, fade and distance, before walls, none until the audio has taken it. */
  gain: number | null;
  /** The share of it heard unobstructed by the level's walls, from 0 to 1, none until the audio has taken it. */
  occlusion: number | null;
  /** What the walls in its way let through in each band (below 800 Hz, to 8 kHz, above), from 0 to 1. */
  transmission: [number | null, number | null, number | null] | null;
  /** How much of it the listener's reverb hears. */
  reverbSend: number | null;
  /** Whether it reaches the ears through the HRTF rather than panned. */
  isBinaural: boolean;
  /** Whether it holds one of the engine's targets, so plays on the device, rather than only simulating. */
  isReal: boolean;
  /** Whether its sound is still being read. */
  isLoading: boolean;
  /** Times the audio started its voice over where its clock says, having starved or ended early. */
  restarts: number;
};

/** How much geometry one shader table entry of a viewport's level draws, across the sectors resident. */
export type WorldSurfaceGeometry = {
  shaderId: number;
  /** Drawables of the level's visuals naming the entry. */
  drawables: number;
  /** Triangles drawn at whole detail, a mesh's once for each place it stands in. */
  triangles: number;
  /** What its base coordinate covers over every draw together. */
  span: WorldSurfaceSpan | null;
  /** The narrowest range any single draw covers. */
  narrowest: WorldSurfaceSpan | null;
};

/** The range a base texture coordinate covers over some of a level's geometry. */
export type WorldSurfaceSpan = {
  uMin: number | null;
  uMax: number | null;
  vMin: number | null;
  vMax: number | null;
};

/**
 * What of the level's world plays, rather than what is drawn of it: weather, campfires, ambient effects, spawned
 * objects and sound.
 */
export type WorldToggles = {
  /** Whether the weather's rain falls and wets surfaces. */
  isRainy: boolean;
  /** Whether the weather's bolts strike. */
  isThundering: boolean;
  /** Whether the weather's wind sways trees and grass. */
  isWindy: boolean;
  /** Whether its campfires burn, as `CZoneCampfire` starts, rather than smoulder out. */
  isCampfireLit: boolean;
  /** Whether the weather's ambient effects play near the camera and bring their wind. */
  isAmbientEffectPlayed: boolean;
  /** Which groups of the level's spawned objects are drawn. */
  isSpawnedProps: boolean;
  isSpawnedItems: boolean;
  isSpawnedWeapons: boolean;
  isSpawnedLamps: boolean;
  /** Whether the spawned objects a new game releases are drawn too, each with its group. */
  isSpawnedReleased: boolean;
  /**
   * Whether the artefacts that lie hidden until a detector reveals them are drawn and lit too, as if one revealed them
   * all, each with its group.
   */
  isSpawnedDetectorHidden: boolean;
  /**
   * Spawned objects hidden individually regardless of group, by pick name in ascending order: a level spawn object's
   * index, or a hosted object's provider-given name.
   */
  hiddenSpawnObjects: Array<number>;
  /** What of the level's sound is heard while the viewport listens. */
  sound: WorldSoundToggles;
};

/** Every `kind` the `WorldViewportEvent` union is told apart by, so a switch or a comparison names one. */
export enum EWorldViewportEvent {
  /** Where the camera stands, sent while it moves and once more after it stops. */
  CAMERA = "camera",
  /**
   * Whole steps of fly speed the wheel asked for while the secondary button flies the camera, positive faster. The
   * page owns the speed setting and applies them.
   */
  FLY_SPEED = "flySpeed",
  /** Where its weather stands, sent as it changes, a few times a second at most; none while nothing plays. */
  WEATHER = "weather",
}

/** What a viewport's world tells its page. */
export type WorldViewportEvent =
  /** Where the camera stands, sent while it moves and once more after it stops. */
  | { kind: "camera"; pose: WorldCameraPose }
  /**
   * Whole steps of fly speed the wheel asked for while the secondary button flies the camera, positive faster. The
   * page owns the speed setting and applies them.
   */
  | { kind: "flySpeed"; steps: number }
  /** Where its weather stands, sent as it changes, a few times a second at most; none while nothing plays. */
  | { kind: "weather"; report: WorldWeatherReport | null };

/** How a viewport's weather clock runs. */
export type WorldWeatherControl = {
  /** Game seconds a real second, the engine's time factor. */
  factor: number | null;
  isPaused: boolean;
  /** Whether a vanilla cycle stands the sun astronomically rather than by its keyframes. */
  isDynamicSun: boolean;
};

/** The weather effect a viewport plays over its cycle. */
export type WorldWeatherEffectReport = {
  name: string;
  /** Game seconds until the cycle takes over again. */
  remaining: number | null;
};

/** Every `kind` the `WorldWeatherPlay` union is told apart by, so a switch or a comparison names one. */
export enum EWorldWeatherPlay {
  /** Nothing: the level is lit by noon of `default_clear`, standing still. */
  NONE = "none",
  /** A cycle of the level's game, by name, read through the level's source. */
  CYCLE = "cycle",
  /** One keyframe set by hand, played as a cycle of one: its sun stands by its own angles on either engine. */
  KEYFRAME = "keyframe",
}

/** What a level viewport's weather plays. */
export type WorldWeatherPlay =
  /** Nothing: the level is lit by noon of `default_clear`, standing still. */
  | { kind: "none" }
  /** A cycle of the level's game, by name, read through the level's source. */
  | { kind: "cycle"; name: string }
  /** One keyframe set by hand, played as a cycle of one: its sun stands by its own angles on either engine. */
  | { kind: "keyframe"; keyframe: WeatherDescriptor };

/** Where a viewport's weather stands. */
export type WorldWeatherReport = {
  /** Seconds since midnight. */
  time: number | null;
  /** The times of the two keyframes blended between, the effect's own while one plays. */
  between: [number | null, number | null];
  /** How far from the first to the second. */
  weight: number | null;
  /** The effect playing, or none. */
  effect: WorldWeatherEffectReport | null;
  /** How many of the level's modifiers reach the camera. */
  modifiers: number;
  /** What is mixed now as one keyframe, without the modifiers: what a keyframe set by hand starts from. */
  current: WeatherDescriptor;
  /** The ambient effects near the camera, none until the level's particles are read. */
  ambient: WorldAmbientReport | null;
};

/** How a weather handed to a viewport takes over from what it shows. */
export enum EWorldWeatherTransition {
  /** At once, as the first weather a level shows does. */
  CUT = "cut",
  /** Briefly, as an edit of a keyframe set by hand does. */
  EASE = "ease",
  /** Slowly, as another cycle chosen does. */
  FADE = "fade",
}

/** Every `EWorldWeatherTransition` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldWeatherTransition = `${EWorldWeatherTransition}`;
