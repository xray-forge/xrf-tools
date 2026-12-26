import { ContentCopyIcon } from "@xrf/ui/icons/content-copy";
import { FiberManualRecordIcon as RecordIcon } from "@xrf/ui/icons/fiber-manual-record";
import { MapOutlinedIcon as MapIcon } from "@xrf/ui/icons/map-outlined";
import { PhotoCameraOutlinedIcon as PhotoCameraIcon } from "@xrf/ui/icons/photo-camera-outlined";

import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand } from "@/core/commands";
import { LEVEL_KEYBIND_COMMANDS } from "@/core/level/commands";

/**
 * Saves the viewport's finished frame to the screenshots directory without overlays, with helpers when they are chosen.
 */
export const TAKE_LEVEL_SCREENSHOT_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.VIEW,
  chords: ["F9"],
  description:
    "Saves the viewport's finished frame, without its overlays, to the screenshots folder; with the helpers where " +
    "Helpers › Include in screenshots is on.",
  icon: <PhotoCameraIcon />,
  id: "level-viewer/take-screenshot",
  label: "Take screenshot",
});

/**
 * Opens the capture of a level map, like F11 in `demo_record`.
 */
export const CAPTURE_LEVEL_MAP_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.VIEW,
  chords: ["F11"],
  description: "Opens the level map capture: the level seen straight down, saved to the screenshots folder.",
  icon: <MapIcon />,
  id: "level-viewer/capture-map",
  label: "Capture map…",
});

/**
 * Starts or stops recording the viewport with its sound; `shift+F9`, next to the screenshot's `F9`.
 */
export const RECORD_LEVEL_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.VIEW,
  chords: ["shift+F9"],
  description:
    "Starts recording the viewport with what its camera hears to the recordings folder, or stops the recording " +
    "running; the camera is heard whatever window takes the focus meanwhile.",
  icon: <RecordIcon />,
  id: "level-viewer/record",
  label: "Record",
});

/**
 * Copies the camera's position for Go to coordinates; `shift+alt+c`, since `mod+shift+c` is the webview's element
 * picker.
 */
export const COPY_LEVEL_COORDINATES_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.VIEW,
  chords: ["shift+alt+c"],
  description:
    "Puts where the camera stands on the clipboard as its readout states it, `x 0 y 0 z 0 h 0 p 0`, which Go to " +
    "coordinates reads back.",
  icon: <ContentCopyIcon />,
  id: "level-viewer/copy-coordinates",
  label: "Copy coordinates",
});

/**
 * Commands of the level viewer, added to the root commands.
 */
export const LEVEL_VIEWER_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [
  ...LEVEL_KEYBIND_COMMANDS,
  COPY_LEVEL_COORDINATES_KEYBIND_COMMAND,
  TAKE_LEVEL_SCREENSHOT_KEYBIND_COMMAND,
  RECORD_LEVEL_KEYBIND_COMMAND,
  CAPTURE_LEVEL_MAP_KEYBIND_COMMAND,
];
