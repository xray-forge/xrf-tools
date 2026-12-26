import { ILevelViewerImage } from "@/tools/level-viewer/lib/files/level-viewer-image";
import { ILevelMapRect } from "@/tools/level-viewer/lib/map/level-map-capture";

/**
 * Captured level map: its image for the dialog and the area it covers.
 */
export interface ILevelCapture {
  image: ILevelViewerImage;
  area: ILevelMapRect;
}
