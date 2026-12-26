import { describe, expect, it, jest } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";

import { renderWithTheme } from "#/testing/render";

import { FilePickerInput } from "./FilePickerInput";
import { IPathFieldRecents, IPathRecord } from "./path-field-recents";

describe("FilePickerInput", () => {
  it("shows the picked path", () => {
    const { getByDisplayValue } = renderWithTheme(
      <FilePickerInput value={"C:\\gamedata\\config"} onSelect={jest.fn()} />
    );

    expect(getByDisplayValue("C:\\gamedata\\config")).toBeInTheDocument();
  });

  it("says so when nothing is picked yet", () => {
    const { getByPlaceholderText } = renderWithTheme(<FilePickerInput onSelect={jest.fn()} />);

    expect(getByPlaceholderText("Not selected")).toBeInTheDocument();
  });

  it("leaves the field alone so the path can be selected and copied", async () => {
    const onSelect = jest.fn();

    const { getByRole } = renderWithTheme(<FilePickerInput value={"C:\\gamedata"} onSelect={onSelect} />);

    await userEvent.click(getByRole("textbox"));

    // Clicking the text only selects it.
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("selects from the browse button", async () => {
    const onSelect = jest.fn();

    const { getByLabelText } = renderWithTheme(<FilePickerInput value={"C:\\gamedata"} onSelect={onSelect} />);

    await userEvent.click(getByLabelText("Browse"));

    expect(onSelect).toHaveBeenCalledTimes(1);
  });

  it("takes a typed or pasted path when the caller accepts one", async () => {
    const onChange = jest.fn();

    const { getByRole } = renderWithTheme(<FilePickerInput onChange={onChange} onSelect={jest.fn()} />);

    await userEvent.type(getByRole("textbox"), "D:");

    expect(onChange).toHaveBeenCalled();
  });

  it("stays read only when the caller has no way to accept typed input", async () => {
    const { getByRole } = renderWithTheme(<FilePickerInput value={"C:\\gamedata"} onSelect={jest.fn()} />);

    expect(getByRole("textbox")).toHaveAttribute("readonly");
  });

  it("clears without also opening the dialog", async () => {
    const onSelect = jest.fn();
    const onClear = jest.fn();

    const { getByLabelText } = renderWithTheme(
      <FilePickerInput value={"C:\\gamedata"} onSelect={onSelect} onClear={onClear} />
    );

    await userEvent.click(getByLabelText("Clear"));

    // The clear control sits inside the field, and its click must not open the dialog.
    expect(onClear).toHaveBeenCalledTimes(1);
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("offers nothing to clear when there is no value", () => {
    const { queryByLabelText } = renderWithTheme(<FilePickerInput onSelect={jest.fn()} onClear={jest.fn()} />);

    expect(queryByLabelText("Clear")).not.toBeInTheDocument();
  });

  it("omits the clear control when the caller does not support clearing", () => {
    const { queryByLabelText } = renderWithTheme(<FilePickerInput value={"C:\\gamedata"} onSelect={jest.fn()} />);

    expect(queryByLabelText("Clear")).not.toBeInTheDocument();
  });

  it("does not select while disabled", () => {
    const { getByLabelText, getByRole } = renderWithTheme(
      <FilePickerInput value={"C:\\gamedata"} isDisabled onSelect={jest.fn()} />
    );

    expect(getByLabelText("Browse")).toBeDisabled();
    expect(getByRole("textbox")).toBeDisabled();
  });

  it("associates the input with its externally supplied label and description", () => {
    const { getByRole } = renderWithTheme(
      <>
        <label htmlFor={"configs"}>Configs</label>
        <p id={"configs-description"}>Directory of LTX files to validate</p>
        <FilePickerInput id={"configs"} aria-describedby={"configs-description"} onSelect={jest.fn()} />
      </>
    );

    expect(getByRole("textbox", { name: "Configs" })).toHaveAccessibleDescription("Directory of LTX files to validate");
  });

  describe("history", () => {
    const RECORDS: Array<IPathRecord> = [
      { at: Date.now(), path: "C:\\Projects\\stalker\\gamedata-extended\\configs" },
      { at: Date.now() - 60_000, path: "C:\\Projects\\stalker\\gamedata\\configs" },
    ];

    function offered(records: Array<IPathRecord>, actions: Partial<IPathFieldRecents> = {}): IPathFieldRecents {
      return { forget: jest.fn(), pick: jest.fn(), records, ...actions };
    }

    it("offers nothing at all when there is no history", () => {
      const { queryByLabelText } = renderWithTheme(<FilePickerInput onSelect={jest.fn()} recents={offered([])} />);

      expect(queryByLabelText("Recent paths")).not.toBeInTheDocument();
    });

    it("offers each remembered path", async () => {
      const { getByLabelText, getByText } = renderWithTheme(
        <FilePickerInput onSelect={jest.fn()} recents={offered(RECORDS)} />
      );

      await userEvent.click(getByLabelText("Recent paths"));

      // Both paths fit at this width. Longer ones are cut from the front, since `configs` directories differ by their
      // parents.
      expect(getByText(RECORDS[0].path)).toBeInTheDocument();
      expect(getByText(RECORDS[1].path)).toBeInTheDocument();
    });

    it("cuts a path too long for a row from the front, keeping the tail that identifies it", async () => {
      const long: string = "D:\\archive\\mods\\a-very-long-modification-directory-name\\gamedata\\configs";

      const { getByLabelText, getByText } = renderWithTheme(
        <FilePickerInput onSelect={jest.fn()} recents={offered([{ at: Date.now(), path: long }])} />
      );

      await userEvent.click(getByLabelText("Recent paths"));

      const row: HTMLElement = getByText(/configs$/);

      expect(row.textContent?.startsWith("…")).toBe(true);
      expect(row.textContent).toContain("gamedata\\configs");
      expect(getByLabelText(`Forget ${long}`)).toBeInTheDocument();
    });

    it("reports the path that was chosen", async () => {
      const onPickRecent = jest.fn();

      const { getByLabelText, getByText } = renderWithTheme(
        <FilePickerInput onSelect={jest.fn()} recents={offered(RECORDS, { pick: onPickRecent })} />
      );

      await userEvent.click(getByLabelText("Recent paths"));
      await userEvent.click(getByText(RECORDS[1].path));

      expect(onPickRecent).toHaveBeenCalledWith("C:\\Projects\\stalker\\gamedata\\configs");
    });

    it("forgets one entry without choosing it", async () => {
      const onPickRecent = jest.fn();
      const onForgetRecent = jest.fn();

      const { getByLabelText } = renderWithTheme(
        <FilePickerInput
          onSelect={jest.fn()}
          recents={offered(RECORDS, { forget: onForgetRecent, pick: onPickRecent })}
        />
      );

      await userEvent.click(getByLabelText("Recent paths"));
      await userEvent.click(getByLabelText("Forget C:\\Projects\\stalker\\gamedata\\configs"));

      expect(onForgetRecent).toHaveBeenCalledWith("C:\\Projects\\stalker\\gamedata\\configs");
      // The click must not reach the row underneath, which would fill the field with the forgotten path.
      expect(onPickRecent).not.toHaveBeenCalled();
    });
  });
});
