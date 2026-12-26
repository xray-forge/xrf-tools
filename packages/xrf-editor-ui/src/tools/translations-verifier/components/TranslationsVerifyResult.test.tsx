import { describe, expect, it } from "@jest/globals";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { TranslationVerifyResult } from "@xrf/ipc/types/xrf-translation";

import { renderWithProviders } from "@/fixtures/utils/render";

import { TranslationsVerifyResult } from "./TranslationsVerifyResult";

const RESULT: TranslationVerifyResult = {
  outcome: EJobOutcome.COMPLETED,
  duration: 1000,
  checkedTranslationsCount: 1500,
  missingTranslationsCount: 0,
  languages: [],
  engineFindings: [],
};

describe("TranslationsVerifyResult", () => {
  it("calls every language complete only when the run finished", () => {
    const { getByTestId, rerender } = renderWithProviders(<TranslationsVerifyResult result={RESULT} />);

    expect(getByTestId("translations-verify-result")).toHaveTextContent(
      "Every language is complete across 1,500 id(s)"
    );

    rerender(<TranslationsVerifyResult result={{ ...RESULT, outcome: EJobOutcome.CANCELLED }} />);

    expect(getByTestId("translations-verify-result")).toHaveTextContent("Stopped after 1,500 id(s), 0 problem(s)");
    expect(getByTestId("translations-verify-result")).not.toHaveTextContent("Every language is complete");
  });
});
