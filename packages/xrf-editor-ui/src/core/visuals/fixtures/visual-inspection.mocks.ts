import { inject, Injectable } from "@wirestate/core";
import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";

import { createRoots } from "@/core/assets/lib/roots";
import { VisualInspectionService } from "@/core/visuals/services/visual-inspection";
import { VisualLoadService } from "@/core/visuals/services/visual-load";

/**
 * Inspection over the loader alone, for panel tests that need an open visual without a tool.
 */
@Injectable()
export class MockVisualInspectionService extends VisualInspectionService {
  public constructor(loadService: VisualLoadService = inject(VisualLoadService)) {
    super(loadService);
  }

  /**
   * Null, because the fixture has no bone controls.
   */
  public get boneControls(): null {
    return null;
  }

  /**
   * Opens a loose visual as the explorer does, with roots centred on the file, so its own tree is searched.
   *
   * @param path - Path of the file on disk.
   * @returns Resolves once the loader settles.
   */
  public async openFile(path: string): Promise<void> {
    await this.loadService.open({ kind: EAssetSource.FILE, path }, createRoots([], path));
  }
}
