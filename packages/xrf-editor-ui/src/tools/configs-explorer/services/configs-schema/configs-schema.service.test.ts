import { describe, expect, it } from "@jest/globals";
import { EConfigsCommand } from "@xrf/ipc/commands/configs";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { LtxSectionSchemaReport } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";

import { mockSessionRead } from "@/fixtures/mocks/session.mocks";
import { mockInjectedService } from "@/fixtures/utils/container";
import { deferred } from "@/fixtures/utils/promise";
import { mockRestoredConfigsProject } from "@/tools/configs-explorer/fixtures/configs-project";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";
import { ConfigsSchemaService } from "@/tools/configs-explorer/services/configs-schema";

describe("ConfigsSchemaService", () => {
  it("keeps a cleared report idle when its read finishes", async () => {
    const response = deferred<Nullable<LtxSectionSchemaReport>>();

    mockIpcCommands({ [EConfigsCommand.READ_SECTION_SCHEMA]: mockSessionRead(() => response.promise) });

    const { service, container } = mockInjectedService(ConfigsSchemaService, [ConfigsProjectService]);

    await mockRestoredConfigsProject(container.get(ConfigsProjectService));

    const reading = service.read("system.ltx", "wpn_base");

    service.clear();
    response.resolve(null);
    await reading;

    expect(service.entry).toBeNull();
    expect(service.section).toBeNull();
    expect(service.report.isIdle).toBe(true);
    expect(service.report.value).toBeNull();
  });
});
