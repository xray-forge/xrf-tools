import { describe, expect, it } from "@jest/globals";
import { ERenderTextureGroup } from "@xrf/ipc/types/xrf-renderer-contract";

import { ELevelTextureFindingRule } from "@/core/level/lib/findings/level-texture-finding-rule";
import { listTextureFindings } from "@/core/level/lib/findings/level-texture-findings";

describe("listTextureFindings", () => {
  it("names a texture only the grass samples under the grass's own rule", () => {
    expect(
      listTextureFindings([{ group: ERenderTextureGroup.GRASS, reason: "missing", reference: "grass\\grass_1" }])
    ).toEqual([{ message: "missing", rule: ELevelTextureFindingRule.GRASS_TEXTURE, subject: "grass\\grass_1" }]);
  });

  it("names every texture the set could not answer for, in its order", () => {
    expect(
      listTextureFindings([
        {
          group: ERenderTextureGroup.SURFACES,
          reason: "The file in the mounted roots is 2x2",
          reference: "trees\\frond",
        },
        { group: ERenderTextureGroup.SURFACES, reason: "missing", reference: "terrain\\terrain_zaton" },
      ])
    ).toEqual([
      {
        message: "The file in the mounted roots is 2x2",
        rule: ELevelTextureFindingRule.TEXTURE,
        subject: "trees\\frond",
      },
      { message: "missing", rule: ELevelTextureFindingRule.TEXTURE, subject: "terrain\\terrain_zaton" },
    ]);
  });

  it("lists nothing where every texture was answered for", () => {
    expect(listTextureFindings([])).toEqual([]);
  });
});
