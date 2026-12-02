import { beforeEach, describe, expect, it } from "@jest/globals";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { listMockInvokeCalls, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { Logger } from "@xrf/logging";

import { NativeRendererRetain } from "@/core/render/lib/native/viewport/native-renderer-retain";
import { muteConsole } from "@/fixtures/utils/console";
import { deferred, flush, IDeferred } from "@/fixtures/utils/promise";

function createRetain(): NativeRendererRetain {
  return new NativeRendererRetain(new Logger("native-renderer-retain.test"));
}

describe("NativeRendererRetain", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("retains once however often taken, and releases the retain the renderer numbered", async () => {
    mockIpcCommands({ [ERenderCommand.RETAIN]: 4 });

    const retain: NativeRendererRetain = createRetain();

    retain.take();
    retain.take();
    retain.release();
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.RETAIN)).toHaveLength(1);
    expect(listMockInvokeCalls(ERenderCommand.RELEASE_RETAIN)).toEqual([{ retain: 4 }]);
  });

  it("releases a retain let go before the renderer answered it, once it answers", async () => {
    const answer: IDeferred<number> = deferred();

    mockIpcCommands({ [ERenderCommand.RETAIN]: () => answer.promise });

    const retain: NativeRendererRetain = createRetain();

    retain.take();
    retain.release();
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.RELEASE_RETAIN)).toHaveLength(0);

    answer.resolve(9);
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.RELEASE_RETAIN)).toEqual([{ retain: 9 }]);
  });

  describe("refused", () => {
    muteConsole("warn");

    it("releases nothing for a retain the renderer refused, and may retain again", async () => {
      mockIpcCommands({
        [ERenderCommand.RETAIN]: () => Promise.reject(new Error("No renderer retain number is left")),
      });

      const retain: NativeRendererRetain = createRetain();

      retain.take();
      retain.release();
      await flush();

      expect(listMockInvokeCalls(ERenderCommand.RELEASE_RETAIN)).toHaveLength(0);

      retain.take();

      expect(listMockInvokeCalls(ERenderCommand.RETAIN)).toHaveLength(2);
    });
  });
});
