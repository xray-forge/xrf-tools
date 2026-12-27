import { describe, expect, it } from "@jest/globals";

import { DEFAULT_RENDER_EXPOSURE_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import { ILevelViewerScreenshotReport } from "@/tools/level-viewer/lib/screenshot/level-viewer-screenshot";
import {
  compareLevelViewerSnapshot,
  ELevelViewerSnapshotStatus,
  ILevelViewerSnapshot,
  ILevelViewerSnapshotEntry,
  LEVEL_VIEWER_SNAPSHOT_FORMAT,
  parseLevelViewerSnapshot,
  serializeLevelViewerSnapshot,
} from "@/tools/level-viewer/lib/snapshot/level-viewer-snapshot";

const CURRENT: ILevelViewerSnapshot = {
  camera: { fieldOfView: 80, heading: 0, pitch: 0, x: 1, y: 0, z: 0 },
  format: LEVEL_VIEWER_SNAPSHOT_FORMAT,
  helpers: { distanceScale: 1, isShown: false, kinds: { lights: false } },
  level: "levels/zaton",
  options: { isGrassy: true },
  output: { scale: 1 },
  settings: {
    antialiasing: "taa",
    reflections: { steps: 96 },
    shadows: { swayRates: [60, 60, 30, 30] },
    textureFiltering: "x",
  },
  weather: { time: 3600 },
};

function compare(
  file: Omit<ILevelViewerSnapshot, "format">,
  level: string = "levels/zaton"
): Record<string, ILevelViewerSnapshotEntry> {
  const entries: Array<ILevelViewerSnapshotEntry> = compareLevelViewerSnapshot(
    { format: LEVEL_VIEWER_SNAPSHOT_FORMAT, ...file },
    CURRENT,
    { exposure: DEFAULT_RENDER_EXPOSURE_SETTINGS, level }
  );

  return Object.fromEntries(entries.map((it: ILevelViewerSnapshotEntry) => [it.key, it]));
}

describe("level view snapshot", () => {
  it("reads back what it writes, and refuses what is not a level view", () => {
    const snapshot: ILevelViewerSnapshot = {
      format: LEVEL_VIEWER_SNAPSHOT_FORMAT,
      settings: { reflections: { steps: 48 } },
    };

    expect(parseLevelViewerSnapshot(serializeLevelViewerSnapshot(snapshot))).toEqual(snapshot);
    expect(() => parseLevelViewerSnapshot("{not json")).toThrow(/not JSON/);
    expect(() => parseLevelViewerSnapshot(JSON.stringify({ format: "other" }))).toThrow(/not a level view/);
  });

  it("changes what differs, as the file has it or as this build bounds it, and passes over what is the same", () => {
    const entries: Record<string, ILevelViewerSnapshotEntry> = compare({
      camera: { fieldOfView: 80 },
      options: { isGrassy: false },
      settings: { reflections: { steps: 48 }, shadows: { swayRates: [10, 60, 30, 30] } },
      weather: { time: 90_000 },
    });

    expect(entries["settings.reflections.steps"]).toMatchObject({
      applied: 48,
      status: ELevelViewerSnapshotStatus.CHANGE,
    });
    expect(entries["settings.shadows.swayRates"]).toMatchObject({
      applied: [15, 60, 30, 30],
      status: ELevelViewerSnapshotStatus.CHANGE,
    });
    expect(entries["weather.time"]).toMatchObject({ applied: 3600, status: ELevelViewerSnapshotStatus.SAME });
    expect(entries["options.isGrassy"].status).toBe(ELevelViewerSnapshotStatus.CHANGE);
    expect(entries["camera.fieldOfView"].status).toBe(ELevelViewerSnapshotStatus.SAME);
  });

  it("leaves out what a screenshot's report adds to its view", () => {
    // Typed by the report, so a key added there must be added here too.
    const added: Record<Exclude<keyof ILevelViewerScreenshotReport, keyof ILevelViewerSnapshot>, unknown> = {
      device: { name: "GPU" },
      frame: { drawCalls: 8 },
      screenshot: { file: "a.png" },
    };

    expect(Object.keys(compare({ options: { isGrassy: false }, ...added }))).toEqual(["options.isGrassy"]);
  });

  it("skips what the view does not take, unless the view draws it so already", () => {
    const entries: Record<string, ILevelViewerSnapshotEntry> = compare({
      options: { isGone: true },
      settings: { antialiasing: "none", reflections: { quality: "medium" }, textureFiltering: "x" },
      unknown: 1,
    } as Omit<ILevelViewerSnapshot, "format">);

    for (const key of ["options.isGone", "settings.antialiasing", "settings.reflections.quality", "unknown"]) {
      expect(entries[key]).toMatchObject({ applied: undefined, status: ELevelViewerSnapshotStatus.SKIP });
    }

    expect(entries["settings.reflections.quality"].reason).toBe("not a setting the view sets for itself");
    expect(entries["settings.textureFiltering"].status).toBe(ELevelViewerSnapshotStatus.SAME);
  });

  it("takes the helpers as the view keeps them: bounded, and only kinds the table has", () => {
    const entries: Record<string, ILevelViewerSnapshotEntry> = compare({
      helpers: {
        distanceScale: 99,
        isScreenshotHelped: "yes",
        isShown: true,
        kinds: { gone: true, lights: false, stalkers: true },
      },
    });

    expect(entries["helpers.isShown"]).toMatchObject({ applied: true, status: ELevelViewerSnapshotStatus.CHANGE });
    expect(entries["helpers.distanceScale"]).toMatchObject({ applied: 4, status: ELevelViewerSnapshotStatus.CHANGE });
    expect(entries["helpers.kinds.stalkers"]).toMatchObject({
      applied: true,
      status: ELevelViewerSnapshotStatus.CHANGE,
    });
    expect(entries["helpers.kinds.lights"].status).toBe(ELevelViewerSnapshotStatus.SAME);

    for (const key of ["helpers.isScreenshotHelped", "helpers.kinds.gone"]) {
      expect(entries[key]).toMatchObject({ applied: undefined, status: ELevelViewerSnapshotStatus.SKIP });
    }
  });

  it("places the camera only on the level it was taken on, its lens anywhere", () => {
    const entries: Record<string, ILevelViewerSnapshotEntry> = compare(
      { camera: { fieldOfView: 60, x: 5 }, level: "levels/zaton" },
      "levels/jupiter"
    );

    expect(entries["camera.x"]).toMatchObject({
      reason: "taken on levels/zaton",
      status: ELevelViewerSnapshotStatus.SKIP,
    });
    expect(entries["camera.fieldOfView"].status).toBe(ELevelViewerSnapshotStatus.CHANGE);
  });
});
