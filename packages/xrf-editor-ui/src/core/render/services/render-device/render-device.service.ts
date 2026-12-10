import { Channel } from "@tauri-apps/api/core";
import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, RefObservable } from "@wirestate/mobx";
import { renderCommands } from "@xrf/ipc/commands/render";
import { RenderDeviceReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

/**
 * The GPU the renderer draws every viewport on and what it can do, the same for all of them: told by the renderer as
 * it starts, as DLSS finishes starting and as it lets the GPU go, whether a viewport is attached or not.
 */
@Injectable()
export class RenderDeviceService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The GPU drawn on; null while the renderer holds none, before its first viewport and after it let the GPU go. */
  @RefObservable()
  public device: Nullable<RenderDeviceReport> = null;

  /**
   * Watches the renderer's device for the window: the renderer keeps one watch a window and forgets it as the page
   * goes, so provisioned again, the new watch replaces the last.
   */
  @OnProvision()
  public onProvision(): void {
    const devices: Channel<Nullable<RenderDeviceReport>> = new Channel<Nullable<RenderDeviceReport>>();

    devices.onmessage = (device: Nullable<RenderDeviceReport>): void => this.setDevice(device);

    void renderCommands
      .watchDevice(devices)
      .catch((error: unknown) => this.log.warn("The renderer refused to tell its device:", error));
  }

  @BoundAction()
  private setDevice(device: Nullable<RenderDeviceReport>): void {
    this.device = device;
  }
}
