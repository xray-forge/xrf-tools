import { renderCommands } from "@xrf/ipc/commands/render";
import { RenderRetainId } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

/**
 * Retain on the native renderer, which keeps its GPU started between viewports.
 *
 * A tool whose viewports come and go takes it on opening, so no viewport waits for the GPU to start.
 */
export class NativeRendererRetain {
  /** Id of the requested retain, which resolves to null when the renderer refused it. */
  private retained: Nullable<Promise<Nullable<RenderRetainId>>> = null;

  /**
   * @param log - Logger that reports a refused retain.
   */
  public constructor(private readonly log: Logger) {}

  /**
   * Retains the renderer, unless retained already.
   */
  public take(): void {
    if (this.retained) {
      return;
    }

    this.retained = renderCommands.retain().catch((error: unknown) => {
      // Harmless: without a retain the GPU starts with the first viewport.
      this.log.warn("The native renderer cannot be retained:", error);

      return null;
    });
  }

  /**
   * Releases the retain, after the renderer has answered the request for it.
   */
  public release(): void {
    const retained: Nullable<Promise<Nullable<RenderRetainId>>> = this.retained;

    this.retained = null;

    void retained?.then((retain: Nullable<RenderRetainId>) => {
      if (retain !== null) {
        return renderCommands.releaseRetain(retain).catch((error: unknown) => {
          this.log.warn("The native renderer's retain cannot be released:", error);
        });
      }
    });
  }
}
