import { describe, expect, it, jest } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";

import { renderWithTheme } from "#/testing/render";

import { ViewportControls } from "./ViewportControls";

describe("ViewportControls", () => {
  it("offers one reset, whatever the viewport is", () => {
    const onReset = jest.fn();
    const { getByLabelText, queryByLabelText } = renderWithTheme(
      <ViewportControls onZoomIn={jest.fn()} onZoomOut={jest.fn()} onReset={onReset} />
    );

    expect(queryByLabelText("Fit to view")).not.toBeInTheDocument();
    expect(getByLabelText("Reset view")).toBeInTheDocument();
  });

  it("says nothing about magnification where there is none to report", () => {
    const { queryByLabelText, getByLabelText } = renderWithTheme(
      <ViewportControls onZoomIn={jest.fn()} onZoomOut={jest.fn()} onReset={jest.fn()} />
    );

    // A scene has no meaningful scale, so it shows no number.
    expect(queryByLabelText("Actual size")).not.toBeInTheDocument();
    expect(getByLabelText("Zoom in")).toBeInTheDocument();
    expect(getByLabelText("Zoom out")).toBeInTheDocument();
  });

  it("makes the magnification it reports the way back to one to one", async () => {
    const onActualSize = jest.fn();
    const { getByLabelText } = renderWithTheme(
      <ViewportControls
        zoom={{ onActualSize, scale: 12.0649 }}
        onZoomIn={jest.fn()}
        onZoomOut={jest.fn()}
        onReset={jest.fn()}
      />
    );
    const readout: HTMLElement = getByLabelText("Actual size");

    expect(readout).toHaveTextContent("1206%");

    await userEvent.click(readout);

    expect(onActualSize).toHaveBeenCalledTimes(1);
  });
});
