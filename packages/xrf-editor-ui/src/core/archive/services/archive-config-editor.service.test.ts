import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { save } from "@tauri-apps/plugin-dialog";
import { EventBus, Injectable } from "@wirestate/core";
import { flowResult } from "@wirestate/mobx";
import { BYTES_PER_MEGABYTE } from "@xrf/format";
import { EArchivesCommand } from "@xrf/ipc/commands/archives";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { ARCHIVES_JOB_PACK, ARCHIVES_JOB_UNPACK } from "@xrf/ipc/types/xrf-editor-archives";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import {
  ArchiveConfigEditorService,
  IArchiveEditedConfig,
} from "@/core/archive/services/archive-config-editor.service";
import { IJobSettledPayload, JOB_SETTLED_EVENT } from "@/core/jobs/lib";
import { JobsService } from "@/core/jobs/services/jobs.service";
import { IInjectedServiceMockDescriptor, mockInjectedService } from "@/fixtures/utils/container";
import { deferred, flush } from "@/fixtures/utils/promise";

enum ETestSection {
  FIRST = "first",
  SECOND = "second",
}

interface ITestConfig extends IArchiveEditedConfig {
  rule: string;
  // Never written to a file, like the paths of a run.
  path: string;
}

const CONFIG: ITestConfig = {
  name: "test",
  header: null,
  mode: "Compress",
  maxVolumeSize: 1900 * BYTES_PER_MEGABYTE,
  volumeExtension: "Db",
  rule: "configs",
  path: "",
};

@Injectable()
class TestConfigEditorService extends ArchiveConfigEditorService<ITestConfig, string, ETestSection> {
  public readonly files: Map<string, Partial<ITestConfig>> = new Map();
  public readonly exported: Array<string> = [];
  public listing: (config: ITestConfig) => Promise<Array<string>> = () => Promise.resolve([]);
  public defaults: () => Promise<ITestConfig> = () => Promise.resolve({ ...CONFIG, name: "defaults" });

  public constructor() {
    super(new Logger(__MODULE_NAME__), {
      kinds: [ARCHIVES_JOB_PACK],
      section: ETestSection.FIRST,
      noun: "test configuration",
      savedKeys: ["name", "header", "mode", "maxVolumeSize", "volumeExtension", "rule"],
      fallback: { ...CONFIG, name: "fallback" },
    });
  }

  protected override onWritten(path: string): void {
    this.exported.push(path);
  }

  protected override readDefaults(): Promise<ITestConfig> {
    return this.defaults();
  }

  protected override readConfig(path: string, current: ITestConfig): Promise<ITestConfig> {
    const file: Partial<ITestConfig> | undefined = this.files.get(path);

    return file ? Promise.resolve({ ...current, ...file }) : Promise.reject(new Error(`No configuration at ${path}`));
  }

  protected override writeConfig(path: string, config: ITestConfig): Promise<unknown> {
    if (path.endsWith(".locked")) {
      return Promise.reject(new Error(`Cannot write ${path}`));
    }

    this.files.set(path, config);

    return Promise.resolve(null);
  }

  protected override listVolumes(config: ITestConfig): Promise<Array<string>> {
    return this.listing(config);
  }
}

function mockEditor(): IInjectedServiceMockDescriptor<TestConfigEditorService> {
  const descriptor: IInjectedServiceMockDescriptor<TestConfigEditorService> =
    mockInjectedService(TestConfigEditorService);

  descriptor.service.open({ ...CONFIG });

  return descriptor;
}

function emitSettled(
  descriptor: IInjectedServiceMockDescriptor<TestConfigEditorService>,
  payload: IJobSettledPayload
): void {
  descriptor.container.get(EventBus).emit<IJobSettledPayload>(JOB_SETTLED_EVENT, payload);
}

describe("ArchiveConfigEditorService defaults", () => {
  beforeEach(resetMockInvoke);

  it("opens the defaults as the tool opens", async () => {
    const { service, container } = mockInjectedService(TestConfigEditorService);

    container.provision();
    await flush();

    expect(service.config?.name).toBe("defaults");
  });

  it("opens the fallback when the defaults cannot be read", async () => {
    const { service } = mockInjectedService(TestConfigEditorService);

    service.defaults = () => Promise.reject(new Error("no backend"));

    await service.load();

    expect(service.config?.name).toBe("fallback");
    expect(service.error).toBeNull();
  });

  it("keeps a configuration that is already open", async () => {
    const { service } = mockEditor();

    await service.load();

    expect(service.config?.name).toBe(CONFIG.name);
  });
});

describe("ArchiveConfigEditorService sections", () => {
  it("opens on the section its subclass names, and opens another when asked", () => {
    const { service } = mockEditor();

    expect(service.section).toBe(ETestSection.FIRST);

    service.openSection(ETestSection.SECOND);

    expect(service.section).toBe(ETestSection.SECOND);
  });
});

describe("ArchiveConfigEditorService configuration files", () => {
  beforeEach(resetMockInvoke);

  it("reads a file over the open configuration and remembers it", async () => {
    const { service } = mockEditor();

    service.files.set("C:\\work\\rules.ltx", { rule: "scripts" });

    await service.importConfig("C:\\work\\rules.ltx");

    expect(service.config).toEqual({ ...CONFIG, rule: "scripts" });
    expect(service.configPath).toBe("C:\\work\\rules.ltx");
    expect(service.configName).toBe("rules.ltx");
    expect(service.isBusy).toBe(false);
  });

  it("holds the busy lane while a file is read", async () => {
    const { service } = mockEditor();

    service.files.set("rules.ltx", { rule: "scripts" });

    const importing = service.importConfig("rules.ltx");

    expect(service.isBusy).toBe(true);

    await importing;

    expect(service.isBusy).toBe(false);
  });

  it("keeps the open configuration and its file when a read fails", async () => {
    const { service } = mockEditor();

    await service.importConfig("missing.ltx");

    expect(service.error).toBe("No configuration at missing.ltx");
    expect(service.config).toEqual(CONFIG);
    expect(service.configPath).toBeNull();
    expect(service.isBusy).toBe(false);
  });

  it("writes the open configuration, remembers the file and tells the subclass", async () => {
    const { service } = mockEditor();

    service.patchConfig({ rule: "scripts" });

    await service.exportConfig("C:\\work\\rules.ltx");

    expect(service.files.get("C:\\work\\rules.ltx")).toEqual({ ...CONFIG, rule: "scripts" });
    expect(service.configName).toBe("rules.ltx");
    expect(service.exported).toEqual(["C:\\work\\rules.ltx"]);
    expect(service.published.unsavedCount).toBe(0);
  });

  it("reports a failed write without remembering the file or telling the subclass", async () => {
    const { service } = mockEditor();

    await service.exportConfig("rules.locked");

    expect(service.error).toBe("Cannot write rules.locked");
    expect(service.configPath).toBeNull();
    expect(service.exported).toEqual([]);
  });

  it("clears a failed read once the next one succeeds", async () => {
    const { service } = mockEditor();

    service.files.set("rules.ltx", {});

    await service.importConfig("missing.ltx");
    await service.importConfig("rules.ltx");

    expect(service.error).toBeNull();
  });

  it("reads and writes nothing while a run of its kinds is in flight", async () => {
    const { service, container } = mockEditor();

    container.get(JobsService).jobs = [
      {
        id: "adopted-pack",
        kind: ARCHIVES_JOB_PACK,
        request: null,
        progress: null,
        isAdopted: true,
        isCancelRequested: false,
      },
    ];
    service.files.set("rules.ltx", { rule: "scripts" });

    await service.importConfig("rules.ltx");
    await service.exportConfig("written.ltx");

    expect(service.config).toEqual(CONFIG);
    expect(service.files.has("written.ltx")).toBe(false);
    expect(service.configPath).toBeNull();
  });
});

describe("ArchiveConfigEditorService edits", () => {
  beforeEach(resetMockInvoke);

  it("asks where to save a configuration no file holds yet, and saves nothing where the dialog is dismissed", async () => {
    const { service } = mockEditor();

    service.patchConfig({ rule: "scripts" });

    expect(service.published.unsavedCount).toBe(1);

    jest.mocked(save).mockResolvedValueOnce(null);

    await expect(service.published.save()).resolves.toBe(false);
    expect(service.files.size).toBe(0);

    jest.mocked(save).mockResolvedValueOnce("C:\\work\\rules");

    await expect(service.published.save()).resolves.toBe(true);
    expect(service.files.get("C:\\work\\rules.ltx")).toEqual({ ...CONFIG, rule: "scripts" });
    expect(service.configPath).toBe("C:\\work\\rules.ltx");
  });

  it("saves nothing from the shell while a file is read, and leaves the read busy", async () => {
    const { service } = mockEditor();

    service.patchConfig({ rule: "scripts" });
    service.files.set("rules.ltx", { rule: "packed" });

    const importing = service.importConfig("rules.ltx");

    expect(service.published.canSave).toBe(false);

    const saving = service.published.save();

    expect(service.isBusy).toBe(true);
    await expect(saving).resolves.toBe(false);
    await importing;

    expect(service.config?.rule).toBe("packed");
    expect(service.files.size).toBe(1);
  });

  it("starts no import or export while a save from the shell asks where", async () => {
    const { service } = mockEditor();
    const asked = deferred<Nullable<string>>();

    service.patchConfig({ rule: "scripts" });
    service.files.set("rules.ltx", { rule: "packed" });
    jest.mocked(save).mockReturnValueOnce(asked.promise);

    const saving = service.published.save();

    expect(service.isBusy).toBe(true);

    await service.importConfig("rules.ltx");
    await service.exportConfig("exported.ltx");

    expect(service.config?.rule).toBe("scripts");
    expect(service.files.has("exported.ltx")).toBe(false);

    asked.resolve("saved.ltx");

    await expect(saving).resolves.toBe(true);
    expect(service.files.get("saved.ltx")).toEqual({ ...CONFIG, rule: "scripts" });
    expect(service.isBusy).toBe(false);
  });

  it("lets a save still asking where go once the window goes", async () => {
    const { service } = mockEditor();
    const asked = deferred<Nullable<string>>();

    service.patchConfig({ rule: "scripts" });
    jest.mocked(save).mockReturnValueOnce(asked.promise);

    void service.published.save();
    service.onDeactivation();
    asked.resolve("saved.ltx");
    await flush();

    expect(service.files.size).toBe(0);
    expect(service.published.isSaving).toBe(false);
  });

  it("saves to the file last read without asking, and keeps the step so an undo goes past the save", async () => {
    const { service } = mockEditor();

    service.files.set("rules.ltx", {});

    await service.importConfig("rules.ltx");

    service.patchConfig({ rule: "scripts" });
    jest.mocked(save).mockClear();

    await service.published.save();

    expect(save).not.toHaveBeenCalled();
    expect(service.files.get("rules.ltx")).toEqual({ ...CONFIG, rule: "scripts" });
    expect(service.published.unsavedCount).toBe(0);

    service.document.history.undo();

    expect(service.config?.rule).toBe(CONFIG.rule);
    expect(service.published.unsavedCount).toBe(1);
  });

  it("lets an import's edits and steps go", async () => {
    const { service } = mockEditor();

    service.files.set("rules.ltx", { rule: "scripts" });
    service.patchConfig({ rule: "edited" });

    await service.importConfig("rules.ltx");

    expect(service.config?.rule).toBe("scripts");
    expect(service.published.unsavedCount).toBe(0);
    expect(service.document.history.undoLabel).toBeNull();
  });

  it("counts an edit after a read as unsaved, and editing it back as saved", async () => {
    const { service } = mockEditor();

    service.files.set("rules.ltx", {});

    await service.importConfig("rules.ltx");

    service.patchConfig({ rule: "scripts" });

    expect(service.published.unsavedCount).toBe(1);

    service.patchConfig({ rule: CONFIG.rule });

    expect(service.published.unsavedCount).toBe(0);
  });

  it("does not count what its subclass leaves out of a file as an edit", async () => {
    const { service } = mockEditor();

    service.files.set("rules.ltx", {});

    await service.importConfig("rules.ltx");

    service.patchConfig({ path: "C:\\out" });

    expect(service.published.unsavedCount).toBe(0);
  });

  it("ignores an edit while no configuration is open", () => {
    const { service } = mockInjectedService(TestConfigEditorService);

    service.patchConfig({ rule: "scripts" });

    expect(service.config).toBeNull();
  });

  it("clears a configuration failure when the configuration or the volume ceiling changes", async () => {
    const { service } = mockEditor();

    await service.importConfig("missing.ltx");

    service.patchConfig({ rule: "scripts" });

    expect(service.error).toBeNull();

    await service.importConfig("missing.ltx");

    service.setVolumeSize("512");

    expect(service.error).toBeNull();
    expect(service.volumeSizeBytes).toBe(512 * BYTES_PER_MEGABYTE);
  });
});

describe("ArchiveConfigEditorService runs", () => {
  beforeEach(resetMockInvoke);

  it("shows a configuration failure before a failed run's", async () => {
    const descriptor = mockEditor();
    const { service, container } = descriptor;

    container.provision();
    await flush();

    emitSettled(descriptor, {
      id: "failed-pack",
      kind: ARCHIVES_JOB_PACK,
      outcome: "failed",
      error: "Could not finish",
      result: null,
    });

    expect(service.error).toBe("Could not finish");

    await service.importConfig("missing.ltx");

    expect(service.error).toBe("No configuration at missing.ltx");
  });

  it("clears a configuration failure when a run of its kinds settles unawaited", async () => {
    const descriptor = mockEditor();
    const { service, container } = descriptor;

    container.provision();
    await flush();

    await service.importConfig("missing.ltx");

    emitSettled(descriptor, {
      id: "adopted-pack",
      kind: ARCHIVES_JOB_PACK,
      outcome: "completed",
      error: null,
      result: "packed",
    });

    expect(service.error).toBeNull();
    expect(service.operation.result).toBe("packed");
  });

  it("keeps a configuration failure when another kind of run settles", async () => {
    const descriptor = mockEditor();
    const { service, container } = descriptor;

    container.provision();
    await flush();

    await service.importConfig("missing.ltx");

    emitSettled(descriptor, {
      id: "adopted-unpack",
      kind: ARCHIVES_JOB_UNPACK,
      outcome: "completed",
      error: null,
      result: null,
    });

    expect(service.error).toBe("No configuration at missing.ltx");
  });
});

describe("ArchiveConfigEditorService header check", () => {
  beforeEach(resetMockInvoke);

  it("records the header keys the backend says the volumes will not hold", async () => {
    const { service } = mockEditor();

    mockIpcCommands({ [EArchivesCommand.LIST_UNSTORED_HEADER_KEYS]: ["level_ver"] });

    await service.checkUnstoredHeaderKeys({ ...CONFIG, volumeExtension: "Xrfdb" });

    expect(service.unstoredHeaderKeys).toEqual(["level_ver"]);
  });

  it("reads a check that fails as none left out", async () => {
    const { service } = mockEditor();

    service.unstoredHeaderKeys = ["level_ver"];
    mockIpcCommands({
      [EArchivesCommand.LIST_UNSTORED_HEADER_KEYS]: () => Promise.reject(new Error("Backend gone")),
    });

    await service.checkUnstoredHeaderKeys(CONFIG);

    expect(service.unstoredHeaderKeys).toEqual([]);
  });
});

describe("ArchiveConfigEditorService destination check", () => {
  beforeEach(resetMockInvoke);

  it("records the volumes the destination already holds", async () => {
    const { service } = mockEditor();

    service.listing = () => Promise.resolve(["C:\\out\\test.db0"]);

    await service.checkDestination({ ...CONFIG, path: "C:\\out" });

    expect(service.publishedVolumes).toEqual(["C:\\out\\test.db0"]);
  });

  it("reads a listing that fails as nothing found", async () => {
    const { service } = mockEditor();

    service.publishedVolumes = ["C:\\out\\test.db0"];
    service.listing = () => Promise.reject(new Error("Access denied"));

    await service.checkDestination(CONFIG);

    expect(service.publishedVolumes).toEqual([]);
  });

  it("keeps the newer listing when an older one answers after it", async () => {
    const older = deferred<Array<string>>();
    const { service } = mockEditor();

    service.listing = () => older.promise;

    const olderCheck = flowResult(service.checkDestination({ ...CONFIG, path: "C:\\old" }));

    service.listing = () => Promise.resolve(["C:\\new\\test.db0"]);

    await service.checkDestination({ ...CONFIG, path: "C:\\new" });

    older.resolve(["C:\\old\\test.db0"]);
    await olderCheck;

    expect(service.publishedVolumes).toEqual(["C:\\new\\test.db0"]);
  });
});
