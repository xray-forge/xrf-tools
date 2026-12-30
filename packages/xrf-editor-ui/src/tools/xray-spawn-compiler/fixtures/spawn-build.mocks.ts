import { SpawnListedLevel } from "@xrf/ipc/types/xray-spawn-builder";
import { SpawnBuildResult } from "@xrf/ipc/types/xrf-editor-xray-spawn";
import { Finding } from "@xrf/ipc/types/xrf-report";

/**
 * Creates the result of a finished build of zaton and labx8.
 *
 * @param findings - Findings of the report's connections check.
 * @returns The result as the backend reports it.
 */
export function mockSpawnBuildResult(findings: Array<Finding> = []): SpawnBuildResult {
  return {
    outcome: "completed",
    spawn: {
      path: "D:\\qa\\spawn\\qa_levels.spawn",
      levels: ["zaton", "labx8"],
      guid: "00000000-0000-0000-0000-000000000001",
      graphGuid: "00000000-0000-0000-0000-000000000002",
      objects: 1234,
      artefactPoints: 56,
      patrols: 7,
      report: {
        status: "passed",
        checks: [
          { id: "spawn.graph-points", status: "passed", duration: null, findings: [] },
          { id: "spawn.connections", status: "passed", duration: null, findings },
        ],
      },
    },
  };
}

/**
 * Creates a level listing where zaton and labx8 are built and jupiter is not.
 *
 * @returns The listing as the backend reports it.
 */
export function mockSpawnListedLevels(): Array<SpawnListedLevel> {
  return [
    { name: "zaton", caption: "zaton", id: 108, isComplete: true },
    { name: "jupiter", caption: "jupiter", id: 109, isComplete: false },
    { name: "labx8", caption: "labx8", id: 150, isComplete: true },
  ];
}
