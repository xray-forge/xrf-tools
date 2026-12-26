/**
 * Computes the camera distance at which a sphere fills the view.
 *
 * @param radius - Radius of the sphere.
 * @param fieldOfView - Field of view of the camera, in radians.
 * @param margin - Factor of room around the sphere, one for none.
 * @returns The distance from the sphere's centre.
 */
export function toSphereFitDistance(radius: number, fieldOfView: number, margin: number): number {
  return (radius * margin) / Math.sin(fieldOfView / 2);
}
