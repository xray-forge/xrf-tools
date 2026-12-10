import { renderCommands } from "@xrf/ipc/commands/render";
import { RenderRetainId } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

/**
 * A retain on the native renderer, keeping its GPU started between viewports. A tool whose viewports come and go takes
 * it as it opens, so no viewport waits for the GPU to start.
 */
export class NativeRendererRetain {
  /** The retain asked for, answered with its number, or null for one the renderer refused. */
  private retained: Nullable<Promise<Nullable<RenderRetainId>>> = null;

  /**
   * @param log - The owner's logger, which a refused retain is reported on.
   */
  public constructor(private readonly log: Logger) {}

  /** Retains the renderer, unless retained already. */
  public take(): void {
    if (this.retained) {
      return;
    }

    this.retained = renderCommands.retain().catch((error: unknown) => {
      // Nothing breaks without it: the GPU starts with the first viewport, as it does unretained.
      this.log.warn("The native renderer cannot be retained:", error);

      return null;
    });
  }

  /** Lets the retain go, once the renderer answered it where it has not yet. */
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
