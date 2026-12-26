import { Channel } from "@tauri-apps/api/core";
import { Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, RefObservable } from "@wirestate/mobx";
import { renderCommands } from "@xrf/ipc/commands/render";
import { RenderDeviceReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

/**
 * GPU the renderer draws every viewport on, with its capabilities.
 *
 * The renderer reports it as it starts, when DLSS has started and when it releases the GPU, with or without a viewport
 * attached.
 */
@Injectable()
export class RenderDeviceService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** GPU in use, or null while the renderer holds none: before its first viewport and after releasing the GPU. */
  @RefObservable()
  public device: Nullable<RenderDeviceReport> = null;

  /**
   * Watches the renderer's device for the window.
   *
   * The renderer keeps one watch per window and drops it with the page, so a new watch replaces the last.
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
