//! Rays traced on the GPU with ray queries, shared by the detail lighter, the light baker and the AI map's covers.

pub(crate) mod ray_gpu_alpha_face;
pub(crate) mod ray_gpu_alpha_texture;
pub(crate) mod ray_gpu_alpha_textures;
pub(crate) mod ray_gpu_batch;
pub(crate) mod ray_gpu_batch_size;
pub(crate) mod ray_gpu_packet;
pub(crate) mod ray_gpu_plan;
pub(crate) mod ray_gpu_scene;
pub(crate) mod ray_gpu_single;
pub(crate) mod ray_gpu_tracer;
