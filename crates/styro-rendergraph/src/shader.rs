use ahash::AHashMap;
use bytemuck::NoUninit;
use std::borrow::Borrow;
use std::hash::Hash;
use std::{marker::PhantomData, sync::Arc};
use styro_rhi as rhi;
use styro_rhi::traits::*;
use styro_shader_tools::ShaderLib;

use crate::{
    RenderPass,
    resource::{BufferHandle, Res},
};

pub trait ShaderSource {}

impl ShaderSource for &str {}

#[derive(PartialEq, Eq)]
struct ShaderKeyOwner {
    name: Arc<String>,
    raster: rhi::RasterInfo<'static>,
    color_attachments: Vec<rhi::Format>,
}

#[derive(Hash, PartialEq, Eq)]
struct ShaderKeyBorrowed<'a> {
    raster: rhi::RasterInfo<'a>,
    name: str,
}

impl<'a> Borrow<ShaderKeyBorrowed<'a>> for ShaderKeyOwner {
    fn borrow(&self) -> &ShaderKeyBorrowed<'a> {
        todo!()
    }
}

impl Hash for ShaderKeyOwner {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.as_str().hash(state);
        let rhi::RasterInfo {
            topology,
            cull,
            samples,
            alpha_to_coverage,
            color_formats: _,
            depth_format,
            stencil_format,
            blend_state: _,
        } = self.raster;
        topology.hash(state);
        cull.hash(state);
        samples.hash(state);
        alpha_to_coverage.hash(state);
        self.color_attachments.as_slice().hash(state);
        depth_format.hash(state);
        stencil_format.hash(state);
    }
}

struct ShaderResources {
    text_cache: ShaderLib,
    shader_cache: AHashMap<ShaderKeyOwner, rhi::Pipeline>,
}

impl ShaderResources {
    fn get_or_create(
        &self,
        device: &rhi::Device,
        name: &str,
        raster: &rhi::RasterInfo,
    ) -> &rhi::Pipeline {
        let source = self.text_cache.shader(name).unwrap();
        //let entry = self.shader_cache.get(key);

        todo!()
    }
}

pub struct Shader<'frame, Push> {
    pipeline: &'frame rhi::Pipeline,
    _marker: PhantomData<fn() -> &'frame Push>,
}
impl<Push> Copy for Shader<'_, Push> {}
impl<Push> Clone for Shader<'_, Push> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Push: NoUninit> Shader<'_, Push> {
    pub fn draw(
        &self,
        ctx: &mut RenderPass<'_, '_, '_>,
        data: &Push,
        num_indices: u32,
        num_instances: u32,
    ) {
        let data = bytemuck::bytes_of(data);
        ctx.context.command_buffer.set_pipeline(&self.pipeline);
        ctx.context
            .command_buffer
            .draw(data, num_indices, num_instances);
    }

    pub fn draw_indexed(
        &self,
        ctx: &mut RenderPass<'_, '_, '_>,
        data: &Push,
        index_buffer: Res<BufferHandle>,
        num_instances: u32,
    ) {
        let data = bytemuck::bytes_of(data);
        let physical = ctx.context.get_backing(index_buffer);
        let indices = physical.owner;
        ctx.context.command_buffer.set_pipeline(&self.pipeline);
        ctx.context
            .command_buffer
            .draw_indexed(data, indices, num_instances);
    }
}
