import { describe, expect, it } from "@jest/globals";

import { renderWithTheme } from "#/testing/render";

import { FormatCommandResult, IFormatCommandNouns, IFormatCommandOutcome } from "./FormatCommandResult";

const NOUNS: IFormatCommandNouns = { column: "Source", everything: "translation sources", item: "source" };

function outcome(patch: Partial<IFormatCommandOutcome> = {}): IFormatCommandOutcome {
  return {
    duration: 1200,
    invalidFiles: 0,
    startupDuration: 200,
    toFormat: [],
    totalFiles: 34,
    validFiles: 34,
    ...patch,
  };
}

describe("FormatCommandResult", () => {
  it("says a clean run found nothing, in the tool's own nouns", () => {
    const { container } = renderWithTheme(
      <FormatCommandResult isCheck isStopped={false} nouns={NOUNS} result={outcome()} />
    );

    expect(container.textContent).toContain("All translation sources are correctly formatted");
    expect(container.textContent).toContain("sources");
  });

  it("reads the same number as a failure in a check and as work done in a rewrite", () => {
    const found: IFormatCommandOutcome = outcome({ invalidFiles: 2, toFormat: ["a.json", "b.json"], validFiles: 32 });

    expect(
      renderWithTheme(<FormatCommandResult isCheck isStopped={false} nouns={NOUNS} result={found} />).container
        .textContent
    ).toContain("2 source(s) are not correctly formatted");
    expect(
      renderWithTheme(<FormatCommandResult isCheck={false} isStopped={false} nouns={NOUNS} result={found} />).container
        .textContent
    ).toContain("Formatted 2 source(s)");
  });

  it("says how far a stopped run got rather than that everything is formatted", () => {
    const { container } = renderWithTheme(<FormatCommandResult isCheck isStopped nouns={NOUNS} result={outcome()} />);

    expect(container.textContent).toContain("Stopped after 34 source(s), 0 not correctly formatted");
    expect(container.textContent).not.toContain("are correctly formatted");
  });
});
