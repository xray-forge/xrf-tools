import { describe, expect, it } from "@jest/globals";
import { ERenderTextureGroup, ERenderTextureState, RenderTextureReport } from "@xrf/ipc/types/xrf-renderer-contract";

import { ETextureResidency, ILevelSurfaceTexture } from "@/core/level/lib/surface/level-surface-texture";
import {
  ILevelTextureReport,
  listLevelSurfaceTextures,
  toLevelTextureReport,
} from "@/core/level/lib/texture/level-texture-report";

const REPORTS: Array<RenderTextureReport> = [
  {
    group: ERenderTextureGroup.SURFACES,
    reference: "wall\\wall_panel",
    state: { height: 512, isExpanded: false, kind: ERenderTextureState.LOADED, layout: "BC1", levels: 10, width: 512 },
  },
  {
    group: ERenderTextureGroup.SURFACES,
    reference: "terrain\\terrain_zaton",
    state: { kind: ERenderTextureState.NOT_RESIDENT },
  },
  {
    group: ERenderTextureGroup.SURFACES,
    reference: "decal\\decal_poteki",
    state: { kind: ERenderTextureState.LOADING },
  },
  { group: ERenderTextureGroup.SURFACES, reference: "wpn\\gone", state: { kind: ERenderTextureState.MISSING } },
  {
    group: ERenderTextureGroup.SURFACES,
    reference: "wpn\\broken",
    state: { kind: ERenderTextureState.FAILED, reason: "Unknown DDS format" },
  },
];

function mockReport(...textures: Array<ILevelSurfaceTexture>): ILevelTextureReport {
  return {
    notResident: 0,
    residency: new Map(textures.map((it: ILevelSurfaceTexture) => [it.reference, it])),
    findings: textures
      .filter((it: ILevelSurfaceTexture) => it.reason)
      .map((it: ILevelSurfaceTexture) => ({
        group: ERenderTextureGroup.SURFACES,
        reason: it.reason as string,
        reference: it.reference,
      })),
    uploaded: textures.length,
  };
}

function uploaded(reference: string, upload: string | null = null): ILevelSurfaceTexture {
  return { reason: null, reference, state: ETextureResidency.RESIDENT, upload };
}

describe("toLevelTextureReport", () => {
  it("counts a fallback as uploaded, a load on its way as not yet, and one not resident apart", () => {
    const report: ILevelTextureReport = toLevelTextureReport(REPORTS);

    expect(report.uploaded).toBe(3);
    expect(report.notResident).toBe(1);
    expect(report.residency.get("terrain\\terrain_zaton")).toEqual({
      reason: null,
      reference: "terrain\\terrain_zaton",
      state: ETextureResidency.NOT_RESIDENT,
      upload: null,
    });
  });

  it("reports every reference given a fallback, with why, in the order read, and none not resident", () => {
    expect(toLevelTextureReport(REPORTS).findings).toEqual([
      {
        group: ERenderTextureGroup.SURFACES,
        reason: "Nothing in the mounted roots answers to it",
        reference: "wpn\\gone",
      },
      { group: ERenderTextureGroup.SURFACES, reason: "Unknown DDS format", reference: "wpn\\broken" },
    ]);
  });

  it("says how a texture was uploaded, and that an expanded one was", () => {
    const report: ILevelTextureReport = toLevelTextureReport([
      ...REPORTS,
      {
        group: ERenderTextureGroup.SURFACES,
        reference: "sky\\sky_night",
        state: {
          height: 256,
          isExpanded: true,
          kind: ERenderTextureState.LOADED,
          layout: "RGBA16F",
          levels: 1,
          width: 256,
        },
      },
    ]);

    expect(report.residency.get("wall\\wall_panel")).toEqual({
      reason: null,
      reference: "wall\\wall_panel",
      state: ETextureResidency.RESIDENT,
      upload: "512×512 · BC1 · 10 levels",
    });
    expect(report.residency.get("sky\\sky_night")?.upload).toBe("256×256 · RGBA16F · 1 level · expanded");
    expect(report.residency.get("decal\\decal_poteki")?.state).toBe(ETextureResidency.LOADING);
  });
});

describe("listLevelSurfaceTextures", () => {
  it("finds a texture the renderer names by another spelling", () => {
    expect(listLevelSurfaceTextures(["wall\\wall_panel.tga"], toLevelTextureReport(REPORTS))).toEqual([
      uploaded("wall\\wall_panel.tga", "512×512 · BC1 · 10 levels"),
    ]);
  });

  it("says a texture arrived", () => {
    const [texture] = listLevelSurfaceTextures(["decal\\decal_poteki"], mockReport(uploaded("decal\\decal_poteki")));

    expect(texture).toMatchObject({
      reason: null,
      reference: "decal\\decal_poteki",
      state: ETextureResidency.RESIDENT,
    });
  });

  // In the frame, a checker can look like a blending fault.
  it("carries the reason a checker stands in", () => {
    const report: ILevelTextureReport = mockReport({
      reason: "Nothing in the mounted roots answers to it",
      reference: "decal\\decal_poteki",
      state: ETextureResidency.FALLBACK,
      upload: null,
    });

    expect(listLevelSurfaceTextures(["decal\\decal_poteki"], report)).toEqual([
      {
        reason: "Nothing in the mounted roots answers to it",
        reference: "decal\\decal_poteki",
        state: ETextureResidency.FALLBACK,
        upload: null,
      },
    ]);
  });

  it("tells a texture nothing has asked for from one that failed", () => {
    const [texture] = listLevelSurfaceTextures(["wall\\wall_panel"], mockReport());

    expect(texture.state).toBe(ETextureResidency.UNREQUESTED);
    expect(texture.reason).toBeNull();
  });

  it("reads nothing before a level is open", () => {
    expect(listLevelSurfaceTextures(["wall\\wall_panel"])).toEqual([
      {
        reason: null,
        reference: "wall\\wall_panel",
        state: ETextureResidency.UNREQUESTED,
        upload: null,
      },
    ]);
  });

  it("carries how a texture was uploaded through to the entry that names it", () => {
    const [texture] = listLevelSurfaceTextures(
      ["decal\\decal_poteki"],
      mockReport(uploaded("decal\\decal_poteki", "1 level · linear · clamped · aniso 1"))
    );

    expect(texture.upload).toBe("1 level · linear · clamped · aniso 1");
  });

  it("answers for each texture in the order the entry names them", () => {
    const textures: Array<ILevelSurfaceTexture> = listLevelSurfaceTextures(["a", "b", "c"], mockReport(uploaded("b")));

    expect(textures.map((it) => it.reference)).toEqual(["a", "b", "c"]);
    expect(textures.map((it) => it.state)).toEqual([
      ETextureResidency.UNREQUESTED,
      ETextureResidency.RESIDENT,
      ETextureResidency.UNREQUESTED,
    ]);
  });
});
