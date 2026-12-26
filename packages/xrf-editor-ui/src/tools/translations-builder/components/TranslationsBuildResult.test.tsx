import { describe, expect, it } from "@jest/globals";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { renderWithProviders } from "@/fixtures/utils/render";

import { TranslationsBuildResult } from "./TranslationsBuildResult";

describe("TranslationsBuildResult", () => {
  it("says a cancelled build stopped, and does not blame missing sources", () => {
    const { getByTestId } = renderWithProviders(
      <TranslationsBuildResult
        result={{ outcome: EJobOutcome.CANCELLED, duration: 1000, sources: 0, files: 0, languages: [] }}
        outputPath={"C:\\out"}
      />
    );

    expect(getByTestId("translations-build-result")).toHaveTextContent("Stopped after building 0 string table(s)");
    expect(getByTestId("translations-build-result")).not.toHaveTextContent("No translation sources were found");
  });
});
