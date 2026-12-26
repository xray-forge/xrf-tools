import { describe, expect, it } from "@jest/globals";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { VisualTextureDependency } from "@xrf/ipc/types/xrf-visual";

import { mockMaterialDescriptor } from "@/core/visuals/fixtures/visual.mocks";
import {
  describeVisualTextureSummary,
  IVisualTextureSummary,
  summarizeVisualTextures,
} from "@/core/visuals/lib/visual-texture-summary";

const FACE: string = "textures\\act\\act_face.dds";
const BODY: string = "textures\\act\\act_body.dds";

function mockDescriptor(size: number): AssetTextureDescriptor {
  return { size, shape: { width: 512, height: 512, mipmapLevels: 10, format: "DXT5" } };
}

function mockAsset(logicalPath: string): XrayAsset {
  return { container: { kind: "archive", path: "C:\\game\\db" }, logicalPath };
}

function mockResolved(submeshIndex: number, logicalPath: string): VisualTextureDependency {
  return {
    submeshIndex,
    reference: logicalPath,
    resolution: { kind: "resolved", searchPath: "asset", assets: [mockAsset(logicalPath)] },
  };
}

function mockMissing(submeshIndex: number): VisualTextureDependency {
  return { submeshIndex, reference: "wpn\\wpn_absent", resolution: { kind: "missing", roots: ["C:\\game"] } };
}

describe("summarizeVisualTextures", () => {
  it("weighs each file once when submeshes share one", () => {
    // Counting the bytes per reference would double them.
    const summary: IVisualTextureSummary = summarizeVisualTextures({ [FACE]: mockDescriptor(1024) }, [
      mockResolved(0, FACE),
      mockResolved(1, FACE),
    ]);

    expect(summary).toEqual({ files: 1, references: 2, located: 2, bytes: 1024, bumped: 0, degraded: 0 });
    expect(describeVisualTextureSummary(summary)).toBe("1 of 2 textures · 1 KB (2 references)");
  });

  it("reads as a plain count and weight when every reference has its own file", () => {
    const summary: IVisualTextureSummary = summarizeVisualTextures(
      { [FACE]: mockDescriptor(1024), [BODY]: mockDescriptor(3072) },
      [mockResolved(0, FACE), mockResolved(1, BODY)]
    );

    expect(summary).toEqual({ files: 2, references: 2, located: 2, bytes: 4096, bumped: 0, degraded: 0 });
    expect(describeVisualTextureSummary(summary)).toBe("2 textures · 4 KB");
  });

  it("says how much of what was asked for it measured", () => {
    const summary: IVisualTextureSummary = summarizeVisualTextures({ [FACE]: mockDescriptor(2048) }, [
      mockResolved(0, FACE),
      mockMissing(1),
    ]);

    expect(summary).toEqual({ files: 1, references: 2, located: 1, bytes: 2048, bumped: 0, degraded: 0 });
    expect(describeVisualTextureSummary(summary)).toBe("1 of 2 textures · 2 KB");
  });

  it("counts a located file the backend could not describe as unmeasured", () => {
    // A file without a descriptor has an unknown size.
    const summary: IVisualTextureSummary = summarizeVisualTextures({}, [mockResolved(0, FACE)]);

    expect(summary).toEqual({ files: 0, references: 1, located: 1, bytes: 0, bumped: 0, degraded: 0 });
    expect(describeVisualTextureSummary(summary)).toBe("0 of 1 texture · 0 B");
  });

  it("counts bumped materials once per reference and says how many are degraded", () => {
    // Two submeshes with one texture share one material, as in the engine.
    const summary: IVisualTextureSummary = summarizeVisualTextures(
      { [FACE]: mockDescriptor(1024), [BODY]: mockDescriptor(1024) },
      [mockResolved(0, FACE), mockResolved(1, FACE), mockResolved(2, BODY)],
      {
        [FACE]: mockMaterialDescriptor({ outcome: "bumped" }),
        [BODY]: mockMaterialDescriptor({ outcome: "dummy" }),
      }
    );

    expect(summary.bumped).toBe(2);
    expect(summary.degraded).toBe(1);
    expect(describeVisualTextureSummary(summary)).toBe("2 of 3 textures · 2 KB (3 references) · 2 bumped, 1 degraded");
  });

  it("says nothing about bumps when every material is flat", () => {
    const summary: IVisualTextureSummary = summarizeVisualTextures({ [FACE]: mockDescriptor(1024) }, [
      mockResolved(0, FACE),
    ]);

    expect(describeVisualTextureSummary(summary)).toBe("1 texture · 1 KB");
  });
});
