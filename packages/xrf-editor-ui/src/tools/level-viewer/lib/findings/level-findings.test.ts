import { describe, expect, it } from "@jest/globals";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material";
import { ERenderTextureGroup } from "@xrf/ipc/types/xrf-renderer-contract";
import { SectorSkip } from "@xrf/ipc/types/xrf-visual";
import { WorldSectorSkip } from "@xrf/ipc/types/xrf-world";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ELevelTextureFindingRule } from "@/core/level/lib/findings/level-texture-finding-rule";
import { EMPTY_LEVEL_SPAWN_REPORT } from "@/core/level/lib/spawn/level-spawn-report";
import { mockSurfaceDescriptor } from "@/core/visuals/fixtures/visual.mocks";
import { ELevelFindingRule } from "@/tools/level-viewer/lib/findings/level-finding-rule";
import { ILevelFindingSources, listLevelFindings } from "@/tools/level-viewer/lib/findings/level-findings";

function sectorOf(sector: number, skipped: ReadonlyArray<SectorSkip>): ReadonlyArray<WorldSectorSkip> {
  return skipped.map((skip: SectorSkip) => ({ sector, skip }));
}

function mockSources(overrides: Partial<ILevelFindingSources> = {}): ILevelFindingSources {
  return {
    models: [],
    sectors: [],
    skipped: [],
    spawn: EMPTY_LEVEL_SPAWN_REPORT,
    surfaces: [],
    textures: [],
    ...overrides,
  };
}

describe("listLevelFindings", () => {
  it("says nothing about a level that read cleanly", () => {
    expect(listLevelFindings(mockSources({ surfaces: [mockSurfaceDescriptor()] }))).toEqual([]);
  });

  it("names a texture only the grass samples under the grass's own rule", () => {
    const findings: Array<IEditorFinding> = listLevelFindings(
      mockSources({
        textures: [{ group: ERenderTextureGroup.GRASS, reason: "missing", reference: "grass\\grass_1" }],
      })
    );

    expect(findings).toEqual([
      { message: "missing", rule: ELevelTextureFindingRule.GRASS_TEXTURE, subject: "grass\\grass_1" },
    ]);
  });

  it("names every texture the set could not answer for", () => {
    const findings: Array<IEditorFinding> = listLevelFindings(
      mockSources({
        textures: [
          {
            group: ERenderTextureGroup.SURFACES,
            reason: "The file in the mounted roots is 2x2",
            reference: "trees\\frond",
          },
        ],
      })
    );

    expect(findings).toEqual([
      {
        message: "The file in the mounted roots is 2x2",
        rule: ELevelTextureFindingRule.TEXTURE,
        subject: "trees\\frond",
      },
    ]);
  });

  // An entry naming no shader is not a problem: a level's table carries them, and holding their place is what keeps
  // every later entry on the surface it belongs to.
  it("passes over a table entry that declares nothing", () => {
    const surfaces: Array<XraySurfaceDescriptor> = [mockSurfaceDescriptor({ declaration: { kind: "undeclared" } })];

    expect(listLevelFindings(mockSources({ surfaces }))).toEqual([]);
  });

  it("names the table entry a class was not modelled for, by its index", () => {
    const surfaces: Array<XraySurfaceDescriptor> = [
      mockSurfaceDescriptor(),
      mockSurfaceDescriptor({ declaration: { class: "S_SET", kind: "unmodelled" } }),
    ];
    const findings: Array<IEditorFinding> = listLevelFindings(mockSources({ surfaces }));

    expect(findings).toHaveLength(1);
    expect(findings[0].subject).toBe("shader table entry 1");
    expect(findings[0].message).toContain("S_SET");
    expect(findings[0].rule).toBe(ELevelFindingRule.SURFACE);
  });

  it("says a library that could not be read once, with the reason it gave", () => {
    const surfaces: Array<XraySurfaceDescriptor> = [
      mockSurfaceDescriptor({ declaration: { kind: "unreadable", reason: "truncated chunk" } }),
    ];

    expect(listLevelFindings(mockSources({ surfaces }))[0].message).toContain("truncated chunk");
  });

  // Geometry the packer could not read is simply absent from the picture, which is the hardest kind of wrong to
  // notice: nothing is drawn oddly, something is not drawn at all.
  it("names what a resident sector could not pack, and why it counts as missing", () => {
    const sectors: ReadonlyArray<WorldSectorSkip> = sectorOf(4, [
      { cause: "unsupported", drawable: 91, reason: "progressive geometry" },
    ]);
    const findings: Array<IEditorFinding> = listLevelFindings(mockSources({ skipped: sectors }));

    expect(findings[0].subject).toBe("sector 4, visual 91");
    expect(findings[0].message).toContain("does not model");
    expect(findings[0].rule).toBe(ELevelFindingRule.DRAWABLE);
  });

  it("names a sector that could not be read at all, before the drawables of those that were", () => {
    const findings: Array<IEditorFinding> = listLevelFindings(
      mockSources({
        sectors: [{ name: "7", reason: "truncated chunk" }],
        skipped: sectorOf(4, [{ cause: "malformed", drawable: 2, reason: "bad range" }]),
      })
    );

    expect(findings.map((it) => it.subject)).toEqual(["sector 7", "sector 4, visual 2"]);
    expect(findings[0].message).toBe("Nothing of it is drawn: truncated chunk");
  });

  it("names a spawned visual that could not be read, whose objects are absent", () => {
    const findings: Array<IEditorFinding> = listLevelFindings(
      mockSources({ models: [{ name: "physics\\box", reason: "Failed to read visual" }] })
    );

    expect(findings).toEqual([
      {
        message: "Its objects are not drawn: Failed to read visual",
        rule: ELevelFindingRule.SPAWN,
        subject: "physics\\box",
      },
    ]);
  });

  // A spawn that cannot be read leaves the level without a spawned object, which the picture alone never says.
  it("names the spawn itself where it could not be read, before any visual", () => {
    const findings: Array<IEditorFinding> = listLevelFindings(
      mockSources({
        models: [{ name: "box", reason: "missing" }],
        spawn: { ...EMPTY_LEVEL_SPAWN_REPORT, failure: "Failed to read 'spawns\\all.spawn': truncated chunk" },
      })
    );

    expect(findings.map((it) => it.subject)).toEqual(["spawns\\all.spawn", "box"]);
    expect(findings[0].message).toBe("No spawned object is drawn: Failed to read 'spawns\\all.spawn': truncated chunk");
  });

  it("orders the four sources, so one reading is always in the same place", () => {
    const findings: Array<IEditorFinding> = listLevelFindings({
      models: [{ name: "box", reason: "missing" }],
      sectors: [],
      skipped: sectorOf(0, [{ cause: "malformed", drawable: 1, reason: "bad range" }]),
      spawn: EMPTY_LEVEL_SPAWN_REPORT,
      surfaces: [mockSurfaceDescriptor({ declaration: { kind: "undefined" } })],
      textures: [{ group: ERenderTextureGroup.SURFACES, reason: "missing", reference: "stone" }],
    });

    expect(findings.map((it) => it.rule)).toEqual([
      ELevelTextureFindingRule.TEXTURE,
      ELevelFindingRule.SURFACE,
      ELevelFindingRule.DRAWABLE,
      ELevelFindingRule.SPAWN,
    ]);
  });
});
