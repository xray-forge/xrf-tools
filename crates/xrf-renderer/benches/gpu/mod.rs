//! Timing one of the renderer's shipped compute passes on the GPU, over buffers a bench fills itself.

mod gpu_pass_timer;
mod shader_record;
mod shipped_binding;
mod shipped_shader;

pub(crate) use gpu_pass_timer::GpuPassTimer;
pub(crate) use shader_record::ShaderRecord;
pub(crate) use shipped_binding::ShippedBinding;
pub(crate) use shipped_shader::ShippedShader;
