import { ILevelViewerImage } from "@/tools/level-viewer/lib/files/level-viewer-image";
import { ILevelMapRect } from "@/tools/level-viewer/lib/map/level-map-capture";

/** A level map captured: its picture as the dialog shows it and the ground it covers. */
export interface ILevelCapture {
  image: ILevelViewerImage;
  area: ILevelMapRect;
}
