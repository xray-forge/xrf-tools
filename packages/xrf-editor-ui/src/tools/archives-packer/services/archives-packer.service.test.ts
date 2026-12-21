import { beforeEach, describe, expect, it } from "@jest/globals";
import { EventBus } from "@wirestate/core";
import { BYTES_PER_MEGABYTE } from "@xrf/format";
import { EArchivesCommand } from "@xrf/ipc/commands/archives";
import { EJobsCommand } from "@xrf/ipc/commands/jobs";
import { mockInvoke, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { ArchivePackConfig, ArchivePackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";

import { mockArchivePackResult } from "@/core/archive/fixtures/archive.mocks";
import { ARCHIVE_DB_VOLUME_SIZE_MAX } from "@/core/archive/lib/volume-options";
import { IJobSettledPayload, JOB_SETTLED_EVENT } from "@/core/jobs/lib";
import { IInjectedServiceMockDescriptor, mockInjectedService } from "@/fixtures/utils/container";
import { FALLBACK_PACK_CONFIG } from "@/tools/archives-packer/lib/pack-config";
import { ArchivesPackerService } from "@/tools/archives-packer/services/archives-packer.service";

function mockPackerService(config: ArchivePackConfig = FALLBACK_PACK_CONFIG): ArchivesPackerService {
  const { service } = mockInjectedService(ArchivesPackerService);

  service.open(config);

  return service;
}

describe("ArchivesPackerService defaults", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("opens on the configuration the packer owns", async () => {
    const defaults: ArchivePackConfig = { ...FALLBACK_PACK_CONFIG, name: "from-packer" };

    mockIpcCommands({ [EArchivesCommand.DEFAULT_PACK_CONFIG]: defaults });

    const { service } = mockInjectedService(ArchivesPackerService);

    await service.onProvision();

    expect(service.config).toStrictEqual(defaults);
  });

  it("opens an editable configuration even when the packer cannot answer", async () => {
    mockIpcCommands({
      [EArchivesCommand.DEFAULT_PACK_CONFIG]: () => {
        throw new Error("no backend");
      },
    });

    const { service } = mockInjectedService(ArchivesPackerService);

    await service.onProvision();

    expect(service.config).toStrictEqual(FALLBACK_PACK_CONFIG);
  });
});

describe("ArchivesPackerService editing", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("drops the last result when the configuration it described changes", async () => {
    const service: ArchivesPackerService = mockPackerService();

    mockIpcCommands({
      [EArchivesCommand.PACK_DIRECTORY]: mockArchivePackResult({ volumes: ["gamedata.db"], filesTotal: 1 }),
    });

    await service.pack({ ...FALLBACK_PACK_CONFIG, source: "C:\\in", destination: "C:\\out" }, false);

    expect(service.operation.result).not.toBeNull();

    service.patchConfig({ name: "renamed" });

    expect(service.operation.result).toBeNull();
  });

  it("keeps a failed run reportable instead of throwing at the editor", async () => {
    const service: ArchivesPackerService = mockPackerService();

    mockIpcCommands({
      [EArchivesCommand.PACK_DIRECTORY]: () => {
        throw new Error("source is empty");
      },
    });

    await service.pack({ ...FALLBACK_PACK_CONFIG, source: "C:\\in", destination: "C:\\out" }, false);

    expect(service.error).toBe("source is empty");
    expect(service.operation.result).toBeNull();
    expect(service.isBusy).toBe(false);
  });
});

describe("ArchivesPackerService volume ceiling", () => {
  it("clears the previous result when the ceiling changes", async () => {
    const service = mockPackerService();

    mockIpcCommands({
      [EArchivesCommand.PACK_DIRECTORY]: mockArchivePackResult({ volumes: ["gamedata.db"], filesTotal: 1 }),
    });

    await service.pack({ ...FALLBACK_PACK_CONFIG, source: "C:\\in", destination: "C:\\out" }, false);

    expect(service.operation.result).not.toBeNull();

    service.setVolumeSize("512");

    expect(service.operation.result).toBeNull();
    expect(service.error).toBeNull();
    expect(service.published.unsavedCount).toBe(0);
  });

  it("clears the previous failure when the ceiling changes", async () => {
    const service = mockPackerService();

    mockIpcCommands({
      [EArchivesCommand.PACK_DIRECTORY]: () => {
        throw new Error("cannot pack");
      },
    });

    await service.pack({ ...FALLBACK_PACK_CONFIG, source: "C:\\in", destination: "C:\\out" }, false);

    expect(service.error).toBe("cannot pack");

    service.setVolumeSize("512");

    expect(service.operation.result).toBeNull();
    expect(service.error).toBeNull();
    expect(service.published.unsavedCount).toBe(0);
  });

  it("packs a .db set with the engine's maximum while nothing is typed", () => {
    const service: ArchivesPackerService = mockPackerService();

    expect(service.volumeSizeError).toBeNull();
    expect(service.volumeSizeBytes).toBe(ARCHIVE_DB_VOLUME_SIZE_MAX);
    expect(service.defaultVolumeSizeMegabytes).toBe(1900);
  });

  it("refuses a ceiling the engine would not open", () => {
    const service: ArchivesPackerService = mockPackerService();

    expect(service.maxVolumeSizeMegabytes).toBe(1900);

    service.setVolumeSize("1901");

    expect(service.volumeSizeError).not.toBeNull();
    // Still the configured ceiling, so a rejected value is never the one that gets packed.
    expect(service.volumeSizeBytes).toBe(ARCHIVE_DB_VOLUME_SIZE_MAX);
  });

  it("leaves an xrfdb set in one volume while nothing is typed, and takes any size typed", () => {
    // The engine's ceiling is the .db format's: an xrfdb volume has none but the one asked for.
    const service: ArchivesPackerService = mockPackerService({ ...FALLBACK_PACK_CONFIG, volumeExtension: "Xrfdb" });

    expect(service.maxVolumeSizeMegabytes).toBeNull();
    expect(service.defaultVolumeSizeMegabytes).toBeNull();
    expect(service.volumeSizeBytes).toBeNull();

    service.setVolumeSize("8000");

    expect(service.volumeSizeError).toBeNull();
    expect(service.volumeSizeBytes).toBe(8000 * BYTES_PER_MEGABYTE);

    service.setVolumeSize("0");

    expect(service.volumeSizeError).not.toBeNull();
    expect(service.volumeSizeBytes).toBeNull();
  });

  it("keeps an xrfdb set's configured ceiling while nothing is typed, and takes a larger one typed", () => {
    const service: ArchivesPackerService = mockPackerService({
      ...FALLBACK_PACK_CONFIG,
      maxVolumeSize: 512 * BYTES_PER_MEGABYTE,
      volumeExtension: "Xrfdb",
    });

    expect(service.maxVolumeSizeMegabytes).toBeNull();
    expect(service.defaultVolumeSizeMegabytes).toBe(512);
    expect(service.volumeSizeBytes).toBe(512 * BYTES_PER_MEGABYTE);

    service.setVolumeSize("4096");

    expect(service.volumeSizeError).toBeNull();
    expect(service.volumeSizeBytes).toBe(4096 * BYTES_PER_MEGABYTE);
  });

  it("packs with a usable typed ceiling", () => {
    const service: ArchivesPackerService = mockPackerService();

    service.setVolumeSize("512");

    expect(service.volumeSizeError).toBeNull();
    expect(service.volumeSizeBytes).toBe(512 * BYTES_PER_MEGABYTE);
  });
});

describe("ArchivesPackerService configuration files", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("counts an edit of the defaults as unsaved, with no file to name", () => {
    const service: ArchivesPackerService = mockPackerService();

    service.patchConfig({ excludeExtensions: [".thm"] });

    expect(service.published.unsavedCount).toBe(1);
    expect(service.configName).toBeNull();
  });

  it("counts edits made after an import as unsaved", async () => {
    const imported: ArchivePackConfig = { ...FALLBACK_PACK_CONFIG, excludeExtensions: [".thm"] };

    mockIpcCommands({ [EArchivesCommand.IMPORT_PACK_CONFIG]: imported });

    const service: ArchivesPackerService = mockPackerService();

    await service.importConfig("C:\\configs\\pack.ltx");

    expect(service.published.unsavedCount).toBe(0);
    expect(service.configName).toBe("pack.ltx");

    service.patchConfig({ excludeExtensions: [".thm", ".tga"] });

    expect(service.published.unsavedCount).toBe(1);
  });

  it("does not count the paths a run chooses as unsaved edits", async () => {
    mockIpcCommands({ [EArchivesCommand.IMPORT_PACK_CONFIG]: FALLBACK_PACK_CONFIG });

    const service: ArchivesPackerService = mockPackerService();

    await service.importConfig("C:\\configs\\pack.ltx");

    service.patchConfig({ name: "renamed", source: "C:\\in", destination: "C:\\out" });

    expect(service.published.unsavedCount).toBe(0);
  });

  it("settles the configuration once it is written back", async () => {
    mockIpcCommands({ [EArchivesCommand.IMPORT_PACK_CONFIG]: FALLBACK_PACK_CONFIG });

    const service: ArchivesPackerService = mockPackerService();

    await service.importConfig("C:\\configs\\pack.ltx");

    service.patchConfig({ excludeExtensions: [".thm"] });

    expect(service.published.unsavedCount).toBe(1);

    await service.exportConfig("C:\\configs\\other.ltx");

    expect(service.published.unsavedCount).toBe(0);
    expect(service.configName).toBe("other.ltx");
    expect(mockInvoke).toHaveBeenCalledWith(EArchivesCommand.EXPORT_PACK_CONFIG, {
      path: "C:\\configs\\other.ltx",
      config: service.config,
    });
  });

  // The two serializations carry the same payload, so nothing here may depend on which one a path names: the backend
  // picks the codec from the extension, and this service only ever holds a path.
  it.each(["ltx", "json"])("tracks the same unsaved state whichever format a file names (%s)", async (extension) => {
    const imported: ArchivePackConfig = { ...FALLBACK_PACK_CONFIG, excludeExtensions: [".thm"] };

    mockIpcCommands({ [EArchivesCommand.IMPORT_PACK_CONFIG]: imported });

    const service: ArchivesPackerService = mockPackerService();

    await service.importConfig(`C:\\configs\\pack.${extension}`);

    expect(service.config).toStrictEqual(imported);
    expect(service.configName).toBe(`pack.${extension}`);
    expect(service.published.unsavedCount).toBe(0);

    service.patchConfig({ excludeExtensions: [".thm", ".tga"] });

    expect(service.published.unsavedCount).toBe(1);

    await service.exportConfig(`C:\\configs\\other.${extension}`);

    expect(service.published.unsavedCount).toBe(0);
    expect(service.configName).toBe(`other.${extension}`);
    expect(mockInvoke).toHaveBeenCalledWith(EArchivesCommand.EXPORT_PACK_CONFIG, {
      path: `C:\\configs\\other.${extension}`,
      config: service.config,
    });
  });

  it("reports what the backend refused about a configuration file it cannot read", async () => {
    // An unsupported extension is the backend's refusal, not this service's rule; it only has to surface it.
    mockIpcCommands({
      [EArchivesCommand.IMPORT_PACK_CONFIG]: () => {
        throw new Error("'.txt' is not a packing configuration");
      },
    });

    const service: ArchivesPackerService = mockPackerService();

    await service.importConfig("C:\\configs\\pack.txt");

    expect(service.error).toContain(".txt");
    expect(service.configPath).toBeNull();
  });
});

describe("ArchivesPackerService adoption", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  /**
   * A packer wired the way the tool wires one, with its event handlers live.
   *
   * Provisioned rather than merely resolved, because what is under test here arrives on the event bus: a service that
   * was never provisioned is subscribed to nothing and would pass every assertion by doing nothing at all.
   *
   * @param listed - What the jobs listing answers, which is how a pack is already running before this window loads.
   * @returns The packer and its container.
   */
  function provisionedPacker(
    listed: Array<JobDescription> = []
  ): IInjectedServiceMockDescriptor<ArchivesPackerService> {
    mockIpcCommands({
      [EJobsCommand.LIST]: listed,
      [EJobsCommand.ATTACH]: true,
      [EArchivesCommand.DEFAULT_PACK_CONFIG]: FALLBACK_PACK_CONFIG,
    });

    const descriptor: IInjectedServiceMockDescriptor<ArchivesPackerService> =
      mockInjectedService(ArchivesPackerService);

    descriptor.container.provision();

    return descriptor;
  }

  it("renders the answer of a pack it never awaited", () => {
    // The command replied to a page that no longer exists; the retained result arrives through the event bus.
    const { service, container }: IInjectedServiceMockDescriptor<ArchivesPackerService> = provisionedPacker();
    const result: Partial<ArchivePackResult> = { volumes: ["textures.db0"], filesTotal: 2 };

    container.get(EventBus).emit<IJobSettledPayload>(JOB_SETTLED_EVENT, {
      id: "b8f0",
      kind: "archives.pack",
      outcome: "completed",
      error: null,
      result,
    });

    expect(service.operation.result).toStrictEqual(result);
  });

  it("leaves another tool's job alone", () => {
    const { service, container }: IInjectedServiceMockDescriptor<ArchivesPackerService> = provisionedPacker();

    container.get(EventBus).emit<IJobSettledPayload>(JOB_SETTLED_EVENT, {
      id: "b8f0",
      kind: "archives.unpack",
      outcome: "completed",
      error: null,
      result: { extracted: 4 },
    });

    expect(service.operation.result).toBeNull();
  });

  it("shows why a pack it never awaited failed", () => {
    const { service, container }: IInjectedServiceMockDescriptor<ArchivesPackerService> = provisionedPacker();

    container.get(EventBus).emit<IJobSettledPayload>(JOB_SETTLED_EVENT, {
      id: "b8f0",
      kind: "archives.pack",
      outcome: "failed",
      error: "volume cap refuses particles.xr",
      result: null,
    });

    expect(service.operation.result).toBeNull();
    expect(service.error).toBe("volume cap refuses particles.xr");
  });
});
