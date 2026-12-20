import { describe, expect, it } from "@jest/globals";
import { RenderMemoryReport } from "@xrf/ipc/types/xrf-renderer-contract";

import { renderWithProviders } from "@/fixtures/utils/render";
import { LevelRendererMemorySection } from "@/tools/level-viewer/components/panels/LevelRendererPanel/LevelRendererMemorySection";

const MEMORY: RenderMemoryReport = {
  allocated: 1000,
  budget: null,
  geometryPool: null,
  peakAllocated: 1200,
  reserved: 2000,
  resources: 4,
  sections: [
    { bytes: 600, count: 3, name: "level texture" },
    { bytes: 400, count: 1, name: "graph transient" },
  ],
  texturePool: null,
  total: null,
  used: null,
};

describe("LevelRendererMemorySection", () => {
  it("lists what the GPU allocator holds by name, with each share of all of it", () => {
    const { getByText } = renderWithProviders(<LevelRendererMemorySection memory={MEMORY} />);

    expect(getByText("level texture")).toBeInTheDocument();
    expect(getByText(/60\.0%/)).toBeInTheDocument();
    expect(getByText("graph transient")).toBeInTheDocument();
  });

  it("says the sections are not reported where the backend reports none", () => {
    const { getByText } = renderWithProviders(
      <LevelRendererMemorySection memory={{ ...MEMORY, allocated: null, sections: [] }} />
    );

    expect(getByText("Not reported")).toBeInTheDocument();
  });
});
