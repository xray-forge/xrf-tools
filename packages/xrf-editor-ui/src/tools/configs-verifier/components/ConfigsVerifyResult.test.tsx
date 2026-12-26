import { describe, expect, it } from "@jest/globals";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { LtxProjectVerifyResult } from "@xrf/ipc/types/xrf-ltx-project";

import { renderWithProviders } from "@/fixtures/utils/render";

import { ConfigsVerifyResult } from "./ConfigsVerifyResult";

const RESULT: LtxProjectVerifyResult = {
  outcome: EJobOutcome.COMPLETED,
  checkedFields: 90,
  checkedSections: 30,
  duration: 1000,
  startupDuration: 100,
  findings: [],
  invalidSections: 0,
  skippedSections: 0,
  totalFiles: 12,
  totalSections: 30,
  validSections: 30,
};

describe("ConfigsVerifyResult", () => {
  it("passes a project only when the run finished", () => {
    const { getByTestId, rerender } = renderWithProviders(<ConfigsVerifyResult result={RESULT} />);

    expect(getByTestId("configs-verify-result")).toHaveTextContent("All sections passed validation");

    rerender(<ConfigsVerifyResult result={{ ...RESULT, outcome: EJobOutcome.CANCELLED }} />);

    expect(getByTestId("configs-verify-result")).toHaveTextContent(
      "Stopped after 12 file(s), 0 problem(s) found so far"
    );
    expect(getByTestId("configs-verify-result")).not.toHaveTextContent("passed validation");
  });
});
