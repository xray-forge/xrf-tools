import { describe, expect, it } from "@jest/globals";
import { RayTraceDevice } from "@xrf/ipc/types/xray-level-compiler";

import { describeRayTraceUse, getRayTraceStats, hasRayTraceFallback, listRayTraceUses } from "./ray-trace-use";

const GPU: RayTraceDevice = { kind: "gpu", name: "A GPU (Vulkan)" };
const FALLBACK: RayTraceDevice = { kind: "cpu", fallback: "no Vulkan" };

describe("ray trace uses", () => {
  it("names each device once with the steps it traced for", () => {
    const uses = listRayTraceUses([
      { step: "geometry", tracedOn: null },
      { step: "light", tracedOn: GPU },
      { step: "ai", tracedOn: GPU },
      { step: "light", tracedOn: GPU },
    ]);

    expect(uses.map(describeRayTraceUse)).toEqual(["Rays traced on A GPU (Vulkan) (light, ai)."]);
    expect(hasRayTraceFallback(uses)).toBe(false);
    expect(getRayTraceStats(uses)).toEqual([{ label: "traced rays", value: "A GPU (Vulkan)", tone: undefined }]);
  });

  it("says why the CPU traced in a GPU's place", () => {
    const uses = listRayTraceUses([
      { step: "light", tracedOn: GPU },
      { step: "ai", tracedOn: FALLBACK },
    ]);

    expect(uses.map(describeRayTraceUse)).toEqual([
      "Rays traced on A GPU (Vulkan) (light).",
      "Rays traced on the CPU (ai), as no GPU could: no Vulkan",
    ]);
    expect(getRayTraceStats(uses)).toEqual([
      { label: "traced rays", value: "A GPU (Vulkan), the CPU", tone: "warning" },
    ]);
  });

  it("takes a CPU asked for as no fallback", () => {
    const uses = listRayTraceUses([{ step: "light", tracedOn: { kind: "cpu", fallback: null } }]);

    expect(uses.map(describeRayTraceUse)).toEqual(["Rays traced on the CPU (light)."]);
    expect(hasRayTraceFallback(uses)).toBe(false);
  });

  it("names nothing where no ray was traced", () => {
    expect(getRayTraceStats(listRayTraceUses([{ step: "geometry", tracedOn: null }]))).toEqual([]);
  });
});
