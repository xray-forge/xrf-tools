import { describe, expect, it } from "@jest/globals";

import { renderWithTheme } from "#/testing/render";

import { CommandResult } from "./CommandResult";

describe("CommandResult", () => {
  it("leads with the outcome, which is what the command was run to learn", () => {
    const { getByText } = renderWithTheme(
      <CommandResult headline={"3 problem(s) found in 2 section(s)"} tone={"error"} isStopped={false} stats={[]} />
    );

    expect(getByText("3 problem(s) found in 2 section(s)")).toBeInTheDocument();
  });

  it("renders each stat as a value with its label", () => {
    const { getByText } = renderWithTheme(
      <CommandResult
        headline={"Done"}
        tone={"success"}
        isStopped={false}
        stats={[
          { label: "files", value: 12 },
          { label: "elapsed", value: "1.2 s" },
        ]}
      />
    );

    expect(getByText("12")).toBeInTheDocument();
    expect(getByText("files")).toBeInTheDocument();
    expect(getByText("1.2 s")).toBeInTheDocument();
  });

  it("spells a numeric stat as a count, so a large run reads with its separators", () => {
    const { getByText } = renderWithTheme(
      <CommandResult
        headline={"Done"}
        tone={"success"}
        isStopped={false}
        stats={[{ label: "packed", value: 153221 }]}
      />
    );

    expect(getByText("153,221")).toBeInTheDocument();
  });

  it("takes its severity colour from the palette rather than a literal", () => {
    const { getByText } = renderWithTheme(
      <CommandResult headline={"Failed"} tone={"error"} isStopped={false} stats={[]} />
    );

    const color: string = getComputedStyle(getByText("Failed")).color;

    expect(color).not.toBe("green");
    expect(color).toBeTruthy();
  });

  it("shows nothing of a stopped run as a success, and keeps its problems", () => {
    const { getByText } = renderWithTheme(
      <CommandResult
        headline={"Stopped after 12 files"}
        tone={"success"}
        isStopped={true}
        stats={[
          { label: "read", value: 12, tone: "info" },
          { label: "valid", value: 10, tone: "success" },
          { label: "invalid", value: 2, tone: "error" },
        ]}
      />
    );
    const neutral: string = getComputedStyle(getByText("12")).color;

    expect(getComputedStyle(getByText("Stopped after 12 files")).color).toBe(neutral);
    expect(getComputedStyle(getByText("10")).color).toBe(neutral);
    expect(getComputedStyle(getByText("2")).color).not.toBe(neutral);
  });

  it("omits the findings divider when there are no findings", () => {
    const { container } = renderWithTheme(
      <CommandResult headline={"Done"} tone={"success"} isStopped={false} stats={[]} />
    );

    expect(container.querySelector("hr")).not.toBeInTheDocument();
  });

  it("shows findings when given them", () => {
    const { getByText } = renderWithTheme(
      <CommandResult headline={"Done"} tone={"success"} isStopped={false} stats={[]}>
        <div>finding rows</div>
      </CommandResult>
    );

    expect(getByText("finding rows")).toBeInTheDocument();
  });
});
