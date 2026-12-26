import { describe, expect, it } from "@jest/globals";

import { renderWithTheme } from "#/testing/render";

import { ARCHIVED_CAPTION, TreeRowLabel } from "./TreeRowLabel";

describe("TreeRowLabel", () => {
  it("should render the name, which the tree shows nowhere else", () => {
    // `VirtualizedTree` replaces the row's text with the `renderLabel` result, so the label must include the name.
    const { getByText } = renderWithTheme(<TreeRowLabel label={"w_ak74.ltx"} caption={ARCHIVED_CAPTION} />);

    expect(getByText("w_ak74.ltx")).toBeInTheDocument();
    expect(getByText(ARCHIVED_CAPTION)).toBeInTheDocument();
  });

  it("should say nothing after a name it has nothing to add to", () => {
    const { getByText, queryByText } = renderWithTheme(<TreeRowLabel label={"w_ak74.ltx"} />);

    expect(getByText("w_ak74.ltx")).toBeInTheDocument();
    expect(queryByText(ARCHIVED_CAPTION)).not.toBeInTheDocument();
  });

  it("should spell the archive caption one way for every tree that says it", () => {
    expect(ARCHIVED_CAPTION).toBe("db");
  });
});
