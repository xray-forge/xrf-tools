import { describe, expect, it } from "@jest/globals";
import { ArchiveUnpackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { renderWithProviders } from "@/fixtures/utils/render";

import { ArchivesUnpackResult } from "./ArchivesUnpackResult";

const RESULT: ArchiveUnpackResult = {
  archives: ["C:\\game\\db\\configs.db0"],
  duration: 1000,
  destination: "C:\\out",
  outcome: EJobOutcome.COMPLETED,
  filesTotal: 1500,
  filesUnpacked: 1200,
  prepareDuration: 100,
  unpackedSize: 4096,
  unpackDuration: 900,
};

describe("ArchivesUnpackResult", () => {
  it("counts the archives of a finished run", () => {
    const { getByTestId } = renderWithProviders(<ArchivesUnpackResult result={RESULT} outputPath={"C:\\out"} />);

    expect(getByTestId("archives-unpack-result")).toHaveTextContent("Unpacked 1 archive(s) to C:\\out");
  });

  it("says how far a stopped run got rather than that it unpacked the archives", () => {
    const { getByTestId } = renderWithProviders(
      <ArchivesUnpackResult result={{ ...RESULT, outcome: EJobOutcome.CANCELLED }} outputPath={"C:\\out"} />
    );

    expect(getByTestId("archives-unpack-result")).toHaveTextContent("Stopped after 1,200 of 1,500 entries");
    expect(getByTestId("archives-unpack-result")).not.toHaveTextContent("Unpacked 1 archive(s)");
  });
});
