#![doc = include_str!("../README.md")]

// The derives name this crate by its path, which must resolve inside it too.
extern crate self as xrf_renderer_core;

mod alloc;
mod device;
mod graph;
mod param;
mod pipeline;
mod shader;
mod store;

#[cfg(test)]
mod tests;

pub use wgpu;
pub use xrf_renderer_derive::{IncludedParameters, PassParameters, ShaderPermutation, ShaderStruct};

pub use crate::alloc::{
  BufferInit, FrameEncoder, Span, SpanAllocator, SpanBuffer, SpanGrowth, SpanGrowthPlan, SpanLane, SpanWrites,
  StagedLane, StagedLanes, StagedPiece, StagingBuffer, StagingLane, UploadContext, UploadRing, UploadSlice,
};
#[cfg(not(target_vendor = "apple"))]
pub use crate::device::VulkanDevices;
pub use crate::device::{
  GpuAdapters, GpuErrorScopes, GpuInstanceFlags, GpuInstances, RayQueryDevice, RayQueryDeviceDescriptor, RenderGpu,
};
pub use crate::graph::{
  CompiledGraph, ComputeContext, ComputePassBuilder, EncodeGroup, EncoderContext, EncoderPassBuilder, ExecutedGraph,
  ExecutedGroup, FrameGraph, GraphBindings, GraphBuffer, GraphBufferAccess, GraphBufferDescriptor,
  GraphColorAttachment, GraphCompileOptions, GraphDeclaration, GraphDepthAttachment, GraphOwner, GraphPassKind,
  GraphPassReport, GraphPassTime, GraphReport, GraphResolvedTexture, GraphRuntime, GraphTaggedTime, GraphTexture,
  GraphTextureAccess, GraphTextureDescriptor, GraphTextureReport, GraphTimer, GraphTransientReport, RasterContext,
  RasterPassBuilder, TransientBufferKey, TransientPool, TransientSlot, TransientTextureKey,
};
pub use crate::param::{
  AccelerationStructureBinding, BindGroupCache, IncludedParameters, PassBinding, PassBindingLayout, PassParameters,
  PassResources, ShaderBindings, StorageArray, StorageArrayMut, StorageField, StorageValue, StorageValueMut,
  UniformBinding, UniformField,
};
pub use crate::pipeline::{
  ComputePipelineDescription, LazyPipeline, PipelineCache, PipelineConstants, PipelineMap, PipelineSet,
  RenderPipelineDescription, ShaderLines, ShaderOverride, ShaderPermutation, ShaderSource, VertexLayout,
};
pub use crate::shader::{
  GeneratedShaderFile, ShaderAddressSpace, ShaderAtomicU32, ShaderDeclarations, ShaderLayoutVerifier, ShaderMember,
  ShaderStruct, ShaderType, max_of, round_up,
};
pub use crate::store::{ProxyAllocator, ProxyHandle, ProxyStore, StoreMirror};
