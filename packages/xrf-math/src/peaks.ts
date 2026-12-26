import { clamp } from "#/clamp";

/**
 * Reduces samples to the peaks of a waveform.
 *
 * Each bucket keeps its loudest magnitude, because averaging would hide a short transient such as a gunshot.
 *
 * @param samples - Mono channel data.
 * @param buckets - Number of peaks, normally the pixel width of the waveform.
 * @returns One magnitude per bucket, all zero when there are no samples.
 */
export function extractPeaks(samples: Float32Array, buckets: number): Float32Array {
  const peaks: Float32Array = new Float32Array(Math.max(0, buckets));

  if (!samples.length || buckets <= 0) {
    return peaks;
  }

  const perBucket: number = samples.length / buckets;

  for (let bucket = 0; bucket < buckets; bucket += 1) {
    const start: number = Math.floor(bucket * perBucket);
    const end: number = clamp(Math.floor((bucket + 1) * perBucket), start + 1, samples.length);

    let peak: number = 0;

    for (let index = start; index < end; index += 1) {
      const magnitude: number = Math.abs(samples[index]);

      if (magnitude > peak) {
        peak = magnitude;
      }
    }

    peaks[bucket] = peak;
  }

  return peaks;
}
