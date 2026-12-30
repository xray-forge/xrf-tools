import { beforeEach, describe, expect, it } from "@jest/globals";
import { fireEvent } from "@testing-library/react";
import { Nullable } from "@xrf/types";
import { paperClasses } from "@xrf/ui/layout/card";
import { ReactElement } from "react";

import { EToolId } from "@/core/routing/tool";
import { PickerForm } from "@/core/shell/chrome/PickerForm";
import { clearLocalStorage, getLocalStorageValue, setLocalStorageValue } from "@/core/storage";
import { IPathField, PathFormRow, usePathField } from "@/core/ui/form";
import { renderWithProviders } from "@/fixtures/utils/render";

describe("PickerForm", () => {
  it("carries the standard toolbar so the frame does not change between a form and a workspace", () => {
    const { getByText } = renderWithProviders(<PickerForm title={"Provide spawn file to open"} />, {
      route: "/xray-spawn-editor",
    });

    expect(getByText("X-Ray spawn editor")).toBeInTheDocument();
    expect(getByText("Provide spawn file to open")).toBeInTheDocument();
  });

  it("carries no back button of its own, leaving the way out to the menu's File › Close", () => {
    const { queryByLabelText } = renderWithProviders(<PickerForm title={"Open"} />, { route: "/xray-spawn-editor" });

    expect(queryByLabelText("Close document")).not.toBeInTheDocument();
  });

  it("draws no progress of its own, leaving the one running command to the caption band", () => {
    const busy = renderWithProviders(<PickerForm title={"Open"} isLoading />, { route: "/xray-spawn-editor" });

    // The shell draws the progress bar for a busy tool, so the form must not draw a second one.
    expect(busy.queryByRole("progressbar")).not.toBeInTheDocument();
  });

  it("surfaces an error without hiding the form", () => {
    const { getByText } = renderWithProviders(<PickerForm title={"Open"} error={"Failed to read file"} />, {
      route: "/xray-spawn-editor",
    });

    expect(getByText("Failed to read file")).toBeInTheDocument();
    expect(getByText("Open")).toBeInTheDocument();
  });

  it("says what the command touches before it is run", () => {
    const { getByText } = renderWithProviders(
      <PickerForm title={"Unpack"} description={"Writes the chunks into the destination directory."} />,
      { route: "/xray-spawn-unpacker" }
    );

    expect(getByText("Writes the chunks into the destination directory.")).toBeInTheDocument();
  });

  it("keeps the actions with the parameters they act on", () => {
    const { getByText } = renderWithProviders(<PickerForm title={"Open"} submitLabel={"Open file"} />, {
      route: "/xray-spawn-editor",
    });

    // Both buttons sit inside the form's panel.
    const panel: Nullable<HTMLElement> = getByText("Open").closest(`.${paperClasses.root}`);

    expect(panel).toContainElement(getByText("Open file"));
    expect(panel).toContainElement(getByText("Back"));
  });

  it("renders a result alongside the form", () => {
    const { getByText } = renderWithProviders(<PickerForm title={"Unpack"} result={<div>unpacked 512 files</div>} />, {
      route: "/archives-unpacker",
    });

    expect(getByText("unpacked 512 files")).toBeInTheDocument();
  });

  // The parameters fold away, so only the result scrolls.
  it("folds the parameters away once there is a result to read", () => {
    const { queryByText, getByText } = renderWithProviders(
      <PickerForm title={"Unpack"} result={<div>unpacked 512 files</div>}>
        <div>source directory</div>
      </PickerForm>,
      { route: "/archives-unpacker" }
    );

    expect(getByText("unpacked 512 files")).toBeInTheDocument();
    expect(queryByText("source directory")).not.toBeInTheDocument();
  });

  // Opening them says "I am still working on these", so the next run must not fold them again.
  it("leaves the parameters open once they have been opened by hand", () => {
    const { getByLabelText, getByText, rerender } = renderWithProviders(
      <PickerForm title={"Unpack"} result={<div>first run</div>}>
        <div>source directory</div>
      </PickerForm>,
      { route: "/archives-unpacker" }
    );

    fireEvent.click(getByLabelText("Show parameters"));

    expect(getByText("source directory")).toBeInTheDocument();

    // A new run clears the result first, so the fold logic runs again on the second one.
    rerender(
      <>
        <PickerForm title={"Unpack"}>
          <div>source directory</div>
        </PickerForm>
      </>
    );

    rerender(
      <>
        <PickerForm title={"Unpack"} result={<div>second run</div>}>
          <div>source directory</div>
        </PickerForm>
      </>
    );

    expect(getByText("second run")).toBeInTheDocument();
    expect(getByText("source directory")).toBeInTheDocument();
  });

  // No screen combines a status with a result, so only this test covers the pair.
  it("keeps the status visible while the parameters are folded away", () => {
    const { queryByText, getByText } = renderWithProviders(
      <PickerForm title={"Unpack"} status={<div>Archives unpacked.</div>} result={<div>unpacked 512 files</div>}>
        <div>source directory</div>
      </PickerForm>,
      { route: "/archives-unpacker" }
    );

    expect(queryByText("source directory")).not.toBeInTheDocument();
    expect(getByText("Archives unpacked.")).toBeInTheDocument();
  });

  describe("committing its fields", () => {
    const VALUE_KEY: string = "xrf.form.xray-spawn-editor.file";
    const RECENTS_KEY: string = "xrf.form-recents.xray-spawn-editor.file";

    function SpawnPickerForm(): ReactElement {
      const file: IPathField = usePathField({ tool: EToolId.XRAY_SPAWN_EDITOR, id: "file" });

      return (
        <PickerForm title={"Open spawn"} submitLabel={"Open"} onSubmit={() => undefined}>
          <PathFormRow label={"Spawn file"} field={file} />
        </PickerForm>
      );
    }

    beforeEach(() => {
      clearLocalStorage();
    });

    it("records the paths its rows hold, without any of them being named here", () => {
      setLocalStorageValue(VALUE_KEY, "C:\\projects\\all.spawn");

      const { getByText } = renderWithProviders(<SpawnPickerForm />, { route: "/xray-spawn-editor" });

      expect(getLocalStorageValue(RECENTS_KEY)).toBeNull();

      fireEvent.click(getByText("Open"));

      // The path row registers with the form by itself; without that the code still compiles, so it is asserted here.
      expect(getLocalStorageValue(RECENTS_KEY)).toContain("C:\\\\projects\\\\all.spawn");
    });

    it("records nothing when the submission was refused", () => {
      setLocalStorageValue(VALUE_KEY, "C:\\projects\\all.spawn");

      const { getByText } = renderWithProviders(
        <PickerForm title={"Open spawn"} submitLabel={"Open"} isLoading onSubmit={() => undefined}>
          <div>parameters</div>
        </PickerForm>,
        { route: "/xray-spawn-editor" }
      );

      fireEvent.click(getByText("Open"));

      expect(getLocalStorageValue(RECENTS_KEY)).toBeNull();
    });
  });
});
