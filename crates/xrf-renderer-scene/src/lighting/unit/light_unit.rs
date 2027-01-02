/// Luminance in cd/m² of a light of one in display-encoded units under linear lighting.
///
/// Display-encoded lighting shows a surface as its albedo times the light, and a sun of E lux gives a surface albedo
/// times E/π cd/m². With this unit a clear noon sun (1, 0.8, 0.65 at a scale of 2, 3.3 decoded) comes to about 100 000
/// lx, and its clear sky to a few thousand cd/m², as in reality.
pub const PHYSICAL_LIGHT_UNIT: f32 = 10_000.0;
