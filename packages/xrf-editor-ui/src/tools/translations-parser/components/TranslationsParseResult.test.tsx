import { describe, expect, it } from "@jest/globals";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { renderWithProviders } from "@/fixtures/utils/render";
import {
  mockTranslationParseResult,
  mockTranslationParseStats,
} from "@/tools/translations-parser/fixtures/translation-parse.mocks";

import { TranslationsParseResult } from "./TranslationsParseResult";

describe("TranslationsParseResult", () => {
  it("says a cancelled import or preview stopped", () => {
    const { getByTestId, rerender } = renderWithProviders(
      <TranslationsParseResult
        result={mockTranslationParseResult({
          outcome: EJobOutcome.CANCELLED,
          stats: mockTranslationParseStats({ filesRead: 3, entriesRead: 40 }),
        })}
        outputPath={"C:\\out"}
      />
    );

    expect(getByTestId("translations-parse-result")).toHaveTextContent("Stopped after importing 40 entries as 'eng'");
    expect(getByTestId("translations-parse-result")).not.toHaveTextContent("without complaint");

    rerender(
      <TranslationsParseResult
        result={mockTranslationParseResult({
          outcome: EJobOutcome.CANCELLED,
          isDryRun: true,
          stats: mockTranslationParseStats({ filesRead: 3, entriesRead: 40 }),
        })}
        outputPath={null}
      />
    );

    expect(getByTestId("translations-parse-result")).toHaveTextContent("Preview stopped after 3 table(s)");
  });
});
