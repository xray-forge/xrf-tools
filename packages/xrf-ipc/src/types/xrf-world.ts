// Auto-generated rust bindings. Do not edit it manually.

import { WeatherDescriptor } from "#/types/xrf-environment";
import { RenderLoadFailure } from "#/types/xrf-renderer-contract";
import { SectorSkip } from "#/types/xrf-visual";

/** Ambient effect of the weather playing near a viewport's camera. */
export type WorldAmbientEffectReport = {
  /** Section in `effects.ltx`. */
  name: string;
  /** Effect or group in `particles.xr`. */
  particles: string;
  /** Real time left; zero while the remaining particles die out. */
  remaining: number;
};

/** State of the weather's ambient effects near a viewport's camera. */
export type WorldAmbientReport = {
  /** Effect playing now, if any. */
  effect: WorldAmbientEffectReport | null;
  /** Whether the camera is indoors, where no effect starts. */
  isIndoors: boolean;
  /** Real time until the next effect may start. */
  wait: number;
  /** Effects started since the level opened. */
  played: number;
};

/** Every `kind` the `WorldCamera` union is told apart by, so a switch or a comparison names one. */
export enum EWorldCamera {
  /** Free camera, turned by dragging and moved by keys. */
  FLY = "fly",
  /** Camera orbiting a target, as in a model or texture preview. */
  ORBIT = "orbit",
}

/**
 * Camera of a viewport, as its consumer describes it.
 *
 * Described again with the same start, a camera keeps its current place and takes only the other values.
 */
export type WorldCamera =
  /** Free camera, turned by dragging and moved by keys. */
  | {
      kind: "fly";
      /** Start position, restored on reset. */
      position: [number | null, number | null, number | null];
      /** Point the camera looks at from its start. */
      target: [number | null, number | null, number | null];
      /** Vertical field of view, in degrees. */
      fieldOfView: number | null;
      near: number | null;
      far: number | null;
      /** Walking speed, in metres per second. */
      speed: number | null;
      /** Speed multiplier while the boost key is held. */
      boost: number | null;
      /** Turn per CSS pixel dragged, in radians. */
      sensitivity: number | null;
    }
  /** Camera orbiting a target, as in a model or texture preview. */
  | {
      kind: "orbit";
      /** Start position, restored on reset. */
      position: [number | null, number | null, number | null];
      /** Point the camera looks at and turns around. */
      target: [number | null, number | null, number | null];
      /** Vertical field of view, in degrees. */
      fieldOfView: number | null;
      near: number | null;
      far: number | null;
    };

/** Every `kind` the `WorldCameraCommand` union is told apart by, so a switch or a comparison names one. */
export enum EWorldCameraCommand {
  /** Returns the camera to its start. */
  RESET = "reset",
  /** Multiplies the distance to the target by `step`; above one moves away. */
  DOLLY = "dolly",
}

/** Command to a described camera. */
export type WorldCameraCommand =
  /** Returns the camera to its start. */
  | { kind: "reset" }
  /** Multiplies the distance to the target by `step`; above one moves away. */
  | { kind: "dolly"; step: number | null };

/** Camera position and the point it looks at. */
export type WorldCameraPose = {
  position: [number | null, number | null, number | null];
  target: [number | null, number | null, number | null];
};

/** Reason a drag over a viewport ended. */
export enum EWorldDragEndReason {
  /** The button was released. */
  RELEASED = "released",
  /** The drag was interrupted by Escape, another window or a lost pointer; an edit drag reverts. */
  CANCELLED = "cancelled",
}

/** Every `EWorldDragEndReason` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldDragEndReason = `${EWorldDragEndReason}`;

/** Mouse buttons held during a drag, by their `PointerEvent` roles, which a left-handed mouse swaps. */
export type WorldInputButtons = {
  /** Main button, usually the left. */
  main: boolean;
  /** Secondary button, usually the right. */
  secondary: boolean;
  /** Auxiliary button, usually the wheel press. */
  auxiliary: boolean;
};

/** Every `kind` the `WorldInputEvent` union is told apart by, so a switch or a comparison names one. */
export enum EWorldInputEvent {
  /** A drag began: the main button alone after travelling past a click, any other as soon as it went down. */
  DRAG_START = "dragStart",
  /** The held buttons changed during a drag, with at least one still held. */
  DRAG_BUTTONS = "dragButtons",
  /** Movement since the last move, in CSS pixels, or in the mouse's own counts while the pointer is locked. */
  DRAG_MOVE = "dragMove",
  /** The drag ended, by releasing its last button or by an interruption. */
  DRAG_END = "dragEnd",
  /** Pointer position while nothing drags, in CSS pixels from the viewport element's top left corner. */
  HOVER = "hover",
  /** The wheel turned, in `WheelEvent` units. */
  WHEEL = "wheel",
  /** A key went down; `code` is `KeyboardEvent.code`, the physical key, so it does not depend on the keyboard layout. */
  KEY_DOWN = "keyDown",
  /** A key went up. */
  KEY_UP = "keyUp",
  /** The secondary button was released without dragging; the page suppresses its own menu. */
  CONTEXT_MENU = "contextMenu",
  /** Every held key and button is released: the viewport lost focus, or lost the pointer lock along with its key-ups. */
  RELEASE_ALL = "releaseAll",
}

/** User input over a viewport: drags, already separated from clicks, hover, wheel and keys. */
export type WorldInputEvent =
  /** A drag began: the main button alone after travelling past a click, any other as soon as it went down. */
  | { kind: "dragStart"; buttons: WorldInputButtons; modifiers: WorldInputModifiers }
  /** The held buttons changed during a drag, with at least one still held. */
  | { kind: "dragButtons"; buttons: WorldInputButtons }
  /** Movement since the last move, in CSS pixels, or in the mouse's own counts while the pointer is locked. */
  | { kind: "dragMove"; dx: number | null; dy: number | null }
  /** The drag ended, by releasing its last button or by an interruption. */
  | { kind: "dragEnd"; reason: WorldDragEndReason }
  /** Pointer position while nothing drags, in CSS pixels from the viewport element's top left corner. */
  | { kind: "hover"; x: number | null; y: number | null }
  /** The wheel turned, in `WheelEvent` units. */
  | { kind: "wheel"; deltaX: number | null; deltaY: number | null; deltaMode: number }
  /** A key went down; `code` is `KeyboardEvent.code`, the physical key, so it does not depend on the keyboard layout. */
  | { kind: "keyDown"; code: string }
  /** A key went up. */
  | { kind: "keyUp"; code: string }
  /** The secondary button was released without dragging; the page suppresses its own menu. */
  | { kind: "contextMenu" }
  /** Every held key and button is released: the viewport lost focus, or lost the pointer lock along with its key-ups. */
  | { kind: "releaseAll" };

/** Modifier keys held when a drag began. */
export type WorldInputModifiers = {
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
};

/**
 * Parts of a viewport's level that could not be drawn as asked: drawables left out of the resident sectors, unreadable
 * sectors and unreadable spawned models.
 */
export type WorldLevelFindings = {
  skipped: Array<WorldSectorSkip>;
  sectors: Array<RenderLoadFailure>;
  models: Array<RenderLoadFailure>;
};

/** Pose of a viewport's skinned models: one frame of a motion or the bind pose, with some bones collapsed. */
export type WorldModelPose = {
  /** Motion name; `None` for the bind pose. */
  motion: string | null;
  /** Frame of the motion; one outside it shows the bind pose. */
  frame: number;
  /** Indices of the bones collapsed to nothing, which must include their descendants. */
  hiddenBones: Array<number>;
};

/** Every `kind` the `WorldMusicCommand` union is told apart by, so a switch or a comparison names one. */
export enum EWorldMusicCommand {
  /** Returns to the game's schedule: stops a track chosen by hand and picks the next as the game would. */
  SCHEDULE = "schedule",
  /** Plays a track by its entry name from the start, repeating it until the schedule is restored. */
  PLAY = "play",
  /** Continues the current track from `position`, in milliseconds. */
  SEEK = "seek",
}

/** Command to a level's music. */
export type WorldMusicCommand =
  /** Returns to the game's schedule: stops a track chosen by hand and picks the next as the game would. */
  | { kind: "schedule" }
  /** Plays a track by its entry name from the start, repeating it until the schedule is restored. */
  | { kind: "play"; track: string }
  /** Continues the current track from `position`, in milliseconds. */
  | { kind: "seek"; position: number };

/** Drawable of a level sector that the packer left out, with the reason. */
export type WorldSectorSkip = {
  sector: number;
  skip: SectorSkip;
};

/**
 * Effect of the host's acoustics on a scene's sound: whether they run, the walls they trace, and the reverb around the
 * listener.
 */
export type WorldSoundAcousticsReport = {
  /** Reason the scene plays dry, placed by distance and panning alone; `None` while the acoustics run. */
  failure: string | null;
  /** Triangles the acoustics trace; `None` while the level's walls are being built or when there are none. */
  triangles: number | null;
  /** Reason the walls have no effect although the acoustics run. */
  geometryFailure: string | null;
  /** Decay time of the listener's reverb per band (below 800 Hz, to 8 kHz, above), in seconds. */
  reverbTimes: [number | null, number | null, number | null];
  /** Time taken to read and build the walls, in milliseconds. */
  buildMs: number | null;
  /** Time taken by the last simulation of the sounds' paths through the walls, in milliseconds. */
  directMs: number | null;
  /** Time taken by the last reverb simulation, in milliseconds. */
  reflectionsMs: number | null;
};

/** Volume category of a level's sounds, which the viewer can switch off. */
export enum EWorldSoundCategory {
  MUSIC = "music",
  /** Static sounds, the weather's channels, rain, thunder and ambient effects. */
  AMBIENCE = "ambience",
  /** Sounds of the world's objects: anomalies and campfires. */
  WORLD = "world",
}

/** Every `EWorldSoundCategory` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldSoundCategory = `${EWorldSoundCategory}`;

/** Sound channel of the current ambient, with the wait until its next sound. */
export type WorldSoundChannelReport = {
  /** The `sound_channels.ltx` section. */
  channel: string;
  /** Level time until the next sound. */
  wait: number;
};

/** Sound a scene could not play, with the reason: a missing file, a failed decode, or no free voice. */
export type WorldSoundFinding = {
  /** Sound reference. */
  sound: string;
  /** Source of the sound; `None` when the audio refused it by its reference alone. */
  kind: WorldSoundKind | null;
  reason: string;
};

/** Source of a sound in a level. */
export enum EWorldSoundKind {
  /** Static sound of the level, `level.snd_static`. */
  STATIC = "static",
  /** Music track of the level. */
  MUSIC = "music",
  /** Sound channel of the weather's ambient, around the camera. */
  CHANNEL = "channel",
  /** Sound an ambient effect plays at its start. */
  AMBIENT_EFFECT = "ambientEffect",
  /** Rain loop. */
  RAIN = "rain",
  /** Thunderbolt strike. */
  THUNDER = "thunder",
  /** Zone's `idle_sound`, looped while its idle plays. */
  ANOMALY = "anomaly",
  /** Campfire's idle sound while lit, or its `disabled_sound` while out. */
  CAMPFIRE = "campfire",
  /** Host actor footstep, from its material pair with the ground (`StepSounds`). */
  FOOTSTEP = "footstep",
  /** Body striking a material, such as a hard landing, from the collide sounds of its material pair. */
  IMPACT = "impact",
  /** Firearm drawn, fired, reloaded or switched, from its section's `snd_*` sounds. */
  WEAPON = "weapon",
  /** Item used, from its section's `use_sound`. */
  ITEM = "item",
  /** Explosion of a grenade, a rocket or a gas tank, from its section's `snd_explode`. */
  EXPLOSION = "explosion",
  /** Projectile in flight, such as a rocket, from its section's `snd_fly_sound`. */
  PROJECTILE = "projectile",
}

/** Every `EWorldSoundKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldSoundKind = `${EWorldSoundKind}`;

/** State of a level's music: the current track and its progress, or the wait until the next pick. */
export type WorldSoundMusicReport = {
  /** Entry name of the current track; `None` between tracks. */
  track: string | null;
  /** Time played so far. */
  position: number;
  /** Length of the track; zero between tracks. */
  length: number;
  /** Level time until the next pick; zero while a track plays. */
  wait: number;
  /** Track chosen by hand in place of the schedule; `None` while the schedule picks. */
  chosen: string | null;
  /** Names of every track of the level, sorted. */
  tracks: Array<string>;
};

/**
 * Sound of a viewport's scene: its voices, music, ambient channels, and the sounds that could not play.
 *
 * The world fills in what it schedules; the host's audio fills in the gains and its own findings.
 */
export type WorldSoundReport = {
  /** Whether the scene is heard, through its viewport or another one showing it. */
  isAudible: boolean;
  /** Listener position in engine space. */
  listener: [number | null, number | null, number | null];
  /** Game time of day used by the schedules, in milliseconds. */
  gameTime: number;
  voices: Array<WorldSoundVoiceReport>;
  music: WorldSoundMusicReport | null;
  /** Ambient whose channels play; `None` when the weather names none. */
  ambient: string | null;
  channels: Array<WorldSoundChannelReport>;
  /** Sounds that could not play, with their reasons. */
  findings: Array<WorldSoundFinding>;
  /** Voices playing on the device, and the engine's target count for them. */
  realVoices: number;
  targets: number;
  /** Last measured share of the device period used by the mixer. */
  mixerLoad: number | null;
  /** Effect of the host's acoustics on the scene; `None` until the audio has taken it. */
  acoustics: WorldSoundAcousticsReport | null;
};

/**
 * Sound categories heard while a viewport listens, with a switch for all sound. A sound switched off is silent while
 * its schedule runs on.
 */
export type WorldSoundToggles = {
  isHeard: boolean;
  isMusic: boolean;
  isAmbience: boolean;
  isWorld: boolean;
};

/** Sound a scene plays, and how it is heard. */
export type WorldSoundVoiceReport = {
  /** Emitter id, stable during one play. */
  id: number | null;
  /** Sound reference. */
  sound: string;
  kind: WorldSoundKind;
  category: WorldSoundCategory;
  /** Helper id of the level object the sound plays for, if any. */
  object: number | null;
  /** Position in engine space, or relative to the listener for a 2D sound. */
  position: [number | null, number | null, number | null];
  is2d: boolean;
  /** Distance from the listener in metres; `None` for a 2D sound. */
  distance: number | null;
  /** Linear gain after volume, fade and distance, before walls; `None` until the audio has taken the sound. */
  gain: number | null;
  /** Share of the sound not blocked by the level's walls, from 0 to 1; `None` until the audio has taken the sound. */
  occlusion: number | null;
  /** Share the blocking walls let through per band (below 800 Hz, to 8 kHz, above), from 0 to 1. */
  transmission: [number | null, number | null, number | null] | null;
  /** Share of the sound sent to the listener's reverb. */
  reverbSend: number | null;
  /** Whether the sound plays through the HRTF instead of plain panning. */
  isBinaural: boolean;
  /** Whether the sound holds one of the engine's targets and plays on the device, instead of only being simulated. */
  isReal: boolean;
  /** Whether the sound is still being read. */
  isLoading: boolean;
  /** Times the audio restarted the voice at its clock position after it starved or ended early. */
  restarts: number;
};

/** Geometry drawn by one shader table entry across the resident sectors of a viewport's level. */
export type WorldSurfaceGeometry = {
  shaderId: number;
  /** Drawables of the level's visuals that use the entry. */
  drawables: number;
  /** Triangles drawn at full detail, counting a mesh once per place it stands in. */
  triangles: number;
  /** Range of the base texture coordinate over all draws together. */
  span: WorldSurfaceSpan | null;
  /** Narrowest range covered by a single draw. */
  narrowest: WorldSurfaceSpan | null;
};

/** Range of a base texture coordinate over some of a level's geometry. */
export type WorldSurfaceSpan = {
  uMin: number | null;
  uMax: number | null;
  vMin: number | null;
  vMax: number | null;
};

/** Parts of a level's world that play: weather, campfires, ambient effects, spawned objects and sound. */
export type WorldToggles = {
  /** Whether the weather's rain falls and wets surfaces. */
  isRainy: boolean;
  /** Whether the weather's bolts strike. */
  isThundering: boolean;
  /** Whether the weather's wind sways trees and grass. */
  isWindy: boolean;
  /** Whether campfires burn, the initial state of `CZoneCampfire`, instead of smouldering out. */
  isCampfireLit: boolean;
  /** Whether the weather's ambient effects play near the camera and bring their wind. */
  isAmbientEffectPlayed: boolean;
  /** Whether each group of the level's spawned objects is drawn. */
  isSpawnedProps: boolean;
  isSpawnedItems: boolean;
  isSpawnedWeapons: boolean;
  isSpawnedLamps: boolean;
  /** Whether spawned objects that a new game releases are also drawn, each with its group. */
  isSpawnedReleased: boolean;
  /** Whether artefacts hidden until a detector reveals them are also drawn and lit, each with its group. */
  isSpawnedDetectorHidden: boolean;
  /**
   * Pick names of spawned objects hidden individually, in ascending order: the index of a level spawn object, or the
   * number a provider gave a hosted one.
   */
  hiddenSpawnObjects: Array<number>;
  /** Sounds heard while the viewport listens. */
  sound: WorldSoundToggles;
};

/** Every `kind` the `WorldViewportEvent` union is told apart by, so a switch or a comparison names one. */
export enum EWorldViewportEvent {
  /** Camera pose, sent while it moves and once more after it stops. */
  CAMERA = "camera",
  /**
   * Whole steps of fly speed requested by the wheel while the secondary button is held, positive for faster. The page
   * owns the speed setting and applies them.
   */
  FLY_SPEED = "flySpeed",
  /** Weather state, sent on change a few times per second at most; `None` while nothing plays. */
  WEATHER = "weather",
}

/** Event a viewport's world sends to its page. */
export type WorldViewportEvent =
  /** Camera pose, sent while it moves and once more after it stops. */
  | { kind: "camera"; pose: WorldCameraPose }
  /**
   * Whole steps of fly speed requested by the wheel while the secondary button is held, positive for faster. The page
   * owns the speed setting and applies them.
   */
  | { kind: "flySpeed"; steps: number }
  /** Weather state, sent on change a few times per second at most; `None` while nothing plays. */
  | { kind: "weather"; report: WorldWeatherReport | null };

/** Clock control of a viewport's weather. */
export type WorldWeatherControl = {
  /** Game seconds per real second, the engine's time factor. */
  factor: number | null;
  isPaused: boolean;
  /** Whether a vanilla cycle places the sun astronomically instead of by its keyframes. */
  isDynamicSun: boolean;
};

/** Weather effect a viewport plays over its cycle. */
export type WorldWeatherEffectReport = {
  name: string;
  /** Game seconds until the cycle resumes. */
  remaining: number | null;
};

/** Every `kind` the `WorldWeatherPlay` union is told apart by, so a switch or a comparison names one. */
export enum EWorldWeatherPlay {
  /** No weather: the level is lit by a fixed noon of `default_clear`. */
  NONE = "none",
  /** Named cycle of the level's game, read through the level's source. */
  CYCLE = "cycle",
  /** Keyframe set by hand, played as a cycle of one; the sun uses its angles on either engine. */
  KEYFRAME = "keyframe",
}

/** Weather choice of a level viewport. */
export type WorldWeatherPlay =
  /** No weather: the level is lit by a fixed noon of `default_clear`. */
  | { kind: "none" }
  /** Named cycle of the level's game, read through the level's source. */
  | { kind: "cycle"; name: string }
  /** Keyframe set by hand, played as a cycle of one; the sun uses its angles on either engine. */
  | { kind: "keyframe"; keyframe: WeatherDescriptor };

/** State of a viewport's weather. */
export type WorldWeatherReport = {
  /** Time of day, in seconds since midnight. */
  time: number | null;
  /** Times of the two keyframes being blended, taken from the effect while one plays. */
  between: [number | null, number | null];
  /** Blend weight from the first keyframe to the second. */
  weight: number | null;
  /** Effect playing now, if any. */
  effect: WorldWeatherEffectReport | null;
  /** Number of the level's modifiers that reach the camera. */
  modifiers: number;
  /** Current mix as one keyframe, without the modifiers; the starting point for a keyframe set by hand. */
  current: WeatherDescriptor;
  /** Ambient effects near the camera; `None` until the level's particles are read. */
  ambient: WorldAmbientReport | null;
};

/** Transition from a viewport's current weather to a new one. */
export enum EWorldWeatherTransition {
  /** Immediate, as for the first weather of a level. */
  CUT = "cut",
  /** Short, as for an edit of a keyframe set by hand. */
  EASE = "ease",
  /** Slow, as for a change of cycle. */
  FADE = "fade",
}

/** Every `EWorldWeatherTransition` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WorldWeatherTransition = `${EWorldWeatherTransition}`;
