// Constant shared by the passes that write ray reconstruction's guides: the guides pass over the G-buffer, and the
// refractive water.

// Distance in metres of a reflection whose ray was not traced or met nothing, as for the sky or the prefiltered
// reflection probe.
const RAY_GUIDE_FAR_HIT: f32 = 1000.0;
