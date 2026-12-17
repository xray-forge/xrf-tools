import { describe, expect, it, jest } from "@jest/globals";
import { render, RenderResult } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ArchivePackConfig } from "@xrf/ipc/types/xrf-archive-pack";

import { FALLBACK_PACK_CONFIG } from "@/tools/archives-packer/lib/pack-config";

import { PackerConfirmSummary } from "./PackerConfirmSummary";

const CONFIG: ArchivePackConfig = {
  ...FALLBACK_PACK_CONFIG,
  source: "C:\\work\\gamedata",
  destination: "C:\\work\\db",
  name: "gamedata",
};

function renderSummary(
  publishedVolumes: Array<string>,
  onForceChange: (isForced: boolean) => void,
  config: ArchivePackConfig = CONFIG,
  unstoredHeaderKeys: Array<string> = []
): RenderResult {
  return render(
    <PackerConfirmSummary
      config={config}
      publishedVolumes={publishedVolumes}
      unstoredHeaderKeys={unstoredHeaderKeys}
      isForced={false}
      onForceChange={onForceChange}
    />
  );
}

describe("PackerConfirmSummary", () => {
  it("says nothing about replacing an archive when the destination holds none", () => {
    // A warning shown every time is a warning nobody reads, and it would be untrue besides: a pack into a destination
    // holding no set of this name replaces nothing.
    const { queryByRole, queryByText } = renderSummary([], jest.fn());

    expect(queryByRole("checkbox")).toBeNull();
    expect(queryByText(/already holds/)).toBeNull();
  });

  it("names the header keys an xrfdb set leaves out, and no engine warning about the header", () => {
    const config: ArchivePackConfig = { ...CONFIG, header: null, volumeExtension: "Xrfdb" };
    const { getByText, queryByText } = renderSummary([], jest.fn(), config, ["level_ver", "creator"]);

    expect(getByText(/these header keys are not stored/)).toBeDefined();
    expect(getByText("level_ver, creator")).toBeDefined();
    // No engine reads an xrfdb volume, so none can take it for an encrypted one.
    expect(queryByText(/encrypted Shadow of Chernobyl/)).toBeNull();
  });

  it("asks before replacing volumes the destination already holds", async () => {
    const onForceChange: (isForced: boolean) => void = jest.fn();
    const { getByRole, getByText } = renderSummary(
      ["C:\\work\\db\\gamedata.db0", "C:\\work\\db\\gamedata.db1"],
      onForceChange
    );

    expect(getByText(/already holds 2 volume\(s\) of gamedata\.db/)).toBeDefined();

    await userEvent.click(getByRole("checkbox"));

    expect(onForceChange).toHaveBeenCalledWith(true);
  });
});
