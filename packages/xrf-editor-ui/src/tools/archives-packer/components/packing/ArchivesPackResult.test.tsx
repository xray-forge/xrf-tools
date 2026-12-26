import { describe, expect, it } from "@jest/globals";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { mockArchivePackResult } from "@/core/archive/fixtures/archive.mocks";
import { renderWithProviders } from "@/fixtures/utils/render";

import { ArchivesPackResult } from "./ArchivesPackResult";

describe("ArchivesPackResult", () => {
  it("counts what a finished pack wrote", () => {
    const { getByTestId } = renderWithProviders(<ArchivesPackResult result={mockArchivePackResult()} />);

    expect(getByTestId("archives-pack-result")).toHaveTextContent("Packed 1 file(s) into 1 volume(s)");
  });

  it("says a stopped pack left the output unchanged rather than counting files", () => {
    const { getByTestId } = renderWithProviders(
      <ArchivesPackResult
        result={mockArchivePackResult({ outcome: EJobOutcome.CANCELLED, volumes: [], volumesOpened: [] })}
      />
    );

    expect(getByTestId("archives-pack-result")).toHaveTextContent("The output was left unchanged");
    expect(getByTestId("archives-pack-result")).not.toHaveTextContent("Packed");
  });

  it("counts every volume a stopped forced pack left, closed or not", () => {
    const { getByTestId } = renderWithProviders(
      <ArchivesPackResult
        result={mockArchivePackResult({
          outcome: EJobOutcome.CANCELLED,
          volumes: ["C:\\out\\gamedata.db0"],
          volumesOpened: ["C:\\out\\gamedata.db0", "C:\\out\\gamedata.db1"],
        })}
      />
    );

    expect(getByTestId("archives-pack-result")).toHaveTextContent("2 incomplete volume(s) were left in the output");
  });
});
