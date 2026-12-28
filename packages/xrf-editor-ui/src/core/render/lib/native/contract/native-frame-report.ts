import {
  ERenderAntialiasing,
  RenderFramePhases,
  RenderFrameReport,
  RenderLightsReport,
  RenderParticlesReport,
  RenderStaticReport,
} from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * Use of an empty pool.
 */
const EMPTY_POOL = { capacity: 0, used: 0 } as const;

/**
 * Static draws of a frame without a level.
 */
export const EMPTY_RENDER_STATIC_REPORT: RenderStaticReport = {
  clusters: EMPTY_POOL,
  commands: 0,
  keptClusters: 0,
  keptTriangles: 0,
  lods: EMPTY_POOL,
  movableObjects: 0,
  occludedClusters: 0,
  occludedTriangles: 0,
  places: EMPTY_POOL,
  rows: EMPTY_POOL,
  slots: EMPTY_POOL,
  surfaceList: EMPTY_POOL,
};

/**
 * Local lights of a frame without a level.
 */
const EMPTY_RENDER_LIGHTS_REPORT: RenderLightsReport = {
  atlas: EMPTY_POOL,
  dropped: 0,
  excess: 0,
  fullClusters: 0,
  inView: 0,
  shadowed: 0,
  volumetric: 0,
};

/**
 * Particle systems of a frame without a level.
 */
const EMPTY_RENDER_PARTICLES_REPORT: RenderParticlesReport = {
  drawn: 0,
  effects: 0,
  particles: 0,
  simulated: 0,
  simulationTime: 0,
};

/**
 * Render thread times of a frame that took none.
 */
export const EMPTY_RENDER_FRAME_PHASES: RenderFramePhases = {
  acquire: 0,
  compose: 0,
  load: 0,
  prepare: 0,
  present: 0,
  record: 0,
  encode: 0,
  submit: 0,
  update: 0,
};

/**
 * Frame report of a viewport before its first frame and after it is detached.
 */
export const EMPTY_RENDER_FRAME_REPORT: RenderFrameReport = {
  cpuTime: 0,
  cpuTimes: [],
  drawables: [],
  frameTime: 0,
  frameTimeMax: 0,
  frameTimes: [],
  framesPerSecond: 0,
  gpuTime: null,
  gpuTimes: [],
  graph: null,
  groups: [],
  outputWidth: 0,
  outputHeight: 0,
  antialiasing: ERenderAntialiasing.NONE,
  isRayReconstructed: false,
  height: 0,
  hitches: [],
  isGpuTimed: false,
  isCovered: false,
  isReflex: false,
  job: null,
  latePipelines: 0,
  lights: EMPTY_RENDER_LIGHTS_REPORT,
  memory: {
    allocated: null,
    budget: null,
    geometryPool: null,
    peakAllocated: null,
    reserved: null,
    resources: null,
    sections: [],
    texturePool: null,
    total: null,
    used: null,
  },
  meter: null,
  particles: EMPTY_RENDER_PARTICLES_REPORT,
  passes: [],
  phases: EMPTY_RENDER_FRAME_PHASES,
  reflexLatency: null,
  renderHeight: 0,
  renderLatency: null,
  renderWidth: 0,
  sectorTime: 0,
  staticDraws: EMPTY_RENDER_STATIC_REPORT,
  width: 0,
};
