/// Luminance in cd/m² of a light of one in the engine's units under linear lighting.
///
/// X-Ray lights a surface by its albedo times the light, and a sun of E lux gives a surface albedo times E/π cd/m².
/// With this unit the clear noon sun of an extended tree (`w_clear1`: 1, 0.8, 0.65 at `r2_sun_lumscale` 2, 3.3 decoded)
/// comes to about 100 000 lx, and its clear sky to a few thousand cd/m², as in reality.
pub(crate) const PHYSICAL_LIGHT_UNIT: f32 = 10_000.0;
