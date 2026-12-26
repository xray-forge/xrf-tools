import { isTauri } from "@tauri-apps/api/core";
import { systemCommands } from "@xrf/ipc/commands/system";
import { EUiLogLevel, UiLogLevel, UiLogRecord } from "@xrf/ipc/types/xrf-editor-system";
import { ELogLevel, ILogRecord, LogForwarder, Logger, LOGGER_CONFIG } from "@xrf/logging";
import { Nullable } from "@xrf/types";

/**
 * Forwarder of every logger's lines to the backend's UI log file, in batches.
 *
 * The backend filters the lines again before it writes them.
 */
export class UiLog {
  /** Longest wait for the log to be written before a window closes, in milliseconds. */
  private static readonly CLOSE_TIMEOUT: number = 500;

  /** Backend level of each logger level. */
  private static readonly UI_LEVEL: Readonly<Record<ELogLevel, EUiLogLevel>> = {
    [ELogLevel.ERROR]: EUiLogLevel.ERROR,
    [ELogLevel.WARN]: EUiLogLevel.WARN,
    [ELogLevel.INFO]: EUiLogLevel.INFO,
    [ELogLevel.DEBUG]: EUiLogLevel.DEBUG,
  };

  /** Logger level of each backend level. */
  private static readonly LOGGER_LEVEL: Readonly<Record<UiLogLevel, ELogLevel>> = {
    [EUiLogLevel.ERROR]: ELogLevel.ERROR,
    [EUiLogLevel.WARN]: ELogLevel.WARN,
    [EUiLogLevel.INFO]: ELogLevel.INFO,
    [EUiLogLevel.DEBUG]: ELogLevel.DEBUG,
  };

  /**
   * Converts a forwarded record to the backend's format.
   */
  private static toUiLogRecord(record: ILogRecord): UiLogRecord {
    return { level: UiLog.UI_LEVEL[record.level], scope: record.scope, time: record.time, message: record.message };
  }

  /** Forwarder that receives every logger's lines, or null while not installed. */
  private forwarder: Nullable<LogForwarder> = null;

  /**
   * Starts forwarding every logger's lines, at the level the backend keeps.
   *
   * Call it once as the page starts, before anything logs. Lines logged before the backend answers are queued up to the
   * forwarder's bound, then sent, or dropped when the backend writes no UI log. The queue is also sent when the page is
   * hidden. Outside a Tauri webview, or when already installed, it does nothing.
   */
  public install(): void {
    if (this.forwarder !== null || !isTauri()) {
      return;
    }

    // The default batch size is the most records `write_ui_log` accepts; it refuses a larger batch whole.
    const forwarder: LogForwarder = new LogForwarder((records: Array<ILogRecord>) =>
      systemCommands.writeUiLog(records.map(UiLog.toUiLogRecord))
    );

    this.forwarder = forwarder;
    LOGGER_CONFIG.install(forwarder);
    window.addEventListener("pagehide", this.onPageHide);

    systemCommands.getUiLogLevel().then(
      (level: Nullable<UiLogLevel>) => forwarder.setLevel(level === null ? null : UiLog.LOGGER_LEVEL[level]),
      (error: unknown) => {
        // The level is cleared first, so the forwarder drops this warning.
        forwarder.setLevel(null);
        Logger.warn("Cannot read the UI log level, the UI log stays empty:", error);
      }
    );
  }

  /**
   * Stops forwarding and drops the queued lines.
   */
  public uninstall(): void {
    window.removeEventListener("pagehide", this.onPageHide);

    if (this.forwarder !== null) {
      LOGGER_CONFIG.release(this.forwarder);
    }

    this.forwarder = null;
  }

  /**
   * Sends the queued lines before a window closes.
   *
   * @param timeout - Longest wait in milliseconds, so a slow or failing write never blocks the close.
   * @returns Resolves once every line logged so far is written or dropped, or after the timeout; never rejects.
   */
  public flush(timeout: number = UiLog.CLOSE_TIMEOUT): Promise<void> {
    const forwarder: Nullable<LogForwarder> = this.forwarder;

    if (forwarder === null) {
      return Promise.resolve();
    }

    return new Promise((resolve: () => void) => {
      const timer: ReturnType<typeof setTimeout> = setTimeout(resolve, timeout);

      void forwarder.flush().then(() => {
        clearTimeout(timer);
        resolve();
      });
    });
  }

  /**
   * Sends the queued lines when the page is hidden, the last event sure to run before a close or a reload.
   *
   * Nothing waits for the send, so the page may go before it finishes.
   */
  private readonly onPageHide = (): void => {
    void this.forwarder?.flush();
  };
}

/**
 * UI log of the page.
 *
 * It is not a bound service, because it must record the lines logged before any container exists.
 */
export const UI_LOG: UiLog = new UiLog();
