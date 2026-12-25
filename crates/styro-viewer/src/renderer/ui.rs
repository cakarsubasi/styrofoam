use std::{collections::HashMap, fs::File};

use egui::epaint;
use styro_rendergraph::pass::GraphicsPipeline;
use styro_rendergraph::resource::{
    BufferDesc, BufferUsage, CombinedImageSampler, GpuPtr, ImageDesc, ImageHandle, ImageUsage,
    Persistent, Res,
};
use styro_rendergraph::{Attachment, Frame, Getter as _, Load};
use styro_rhi::{self as rhi, CommandRHI};

pub struct UiData {
    pub screen_size_logical: [f32; 2],
    pub pixels_per_point: f32,
    pub triangles: Vec<egui::ClippedPrimitive>,
    pub textures: egui::TexturesDelta,
}

#[derive(bytemuck::NoUninit, Clone, Copy)]
#[repr(C)]
struct EguiPush {
    vertex: GpuPtr<epaint::Vertex>,
    image: CombinedImageSampler,
    screen_size: [f32; 2],
}

pub struct UiRenderer {
    shader: GraphicsPipeline<EguiPush>,
    textures: HashMap<u64, Persistent<ImageHandle>>,
}

impl UiRenderer {
    pub fn new(device: &mut rhi::Device) -> Self {
        //include_bytes!(concat!(env!("OUT_DIR"), "/classic/egui.spv"));
        let mut spv = File::open("res/spirv/classic/egui.spv").unwrap();
        let text = rhi::read_spv(&mut spv).unwrap();

        // TODO: simpler initialization
        let vertex_ir = rhi::ShaderIR {
            bytes: &text,
            entry: c"vertMain",
        };
        let frag_ir = rhi::ShaderIR {
            bytes: &text,
            entry: c"fragMain",
        };
        let description = rhi::RasterInfo {
            color_formats: &[rhi::Format::R8G8B8A8_Unorm],
            cull: rhi::Cull::NONE,
            blend_state: Some(rhi::BlendInfo {
                color_op: rhi::BlendOp::Add,
                src_color_factor: rhi::BlendFactor::SrcAlpha,
                dst_color_factor: rhi::BlendFactor::OneMinusSrcAlpha,
                alpha_op: rhi::BlendOp::Add,
                src_alpha_factor: rhi::BlendFactor::One,
                dst_alpha_factor: rhi::BlendFactor::DstAlpha,
            }),
            ..Default::default()
        };

        Self {
            shader: GraphicsPipeline::new(device, &vertex_ir, &frag_ir, &description),
            textures: HashMap::new(),
        }
    }

    pub fn run<'frame>(
        &'frame mut self,
        frame: &mut Frame<'_, 'frame>,
        window_image: Res<ImageHandle>,
        update: UiData,
    ) {
        let UiData {
            triangles,
            textures,
            screen_size_logical,
            pixels_per_point,
        } = update;

        for id in textures.free {
            match id {
                egui::TextureId::Managed(id) => {
                    if let Some(_res) = self.textures.remove(&id) {
                        // Maybe I should do something here...
                        //frame.delete(res);
                    }
                }
                _ => panic!(),
            }
        }

        // TODO: should presumably still feed these?
        let _outputs: Vec<_> = textures
            .set
            .into_iter()
            .map(|(id, update)| {
                // TODO: actually is two different sizes
                let size = update.image.size();
                let egui::TextureId::Managed(id) = id else {
                    panic!()
                };
                let texture = if let Some(_) = update.pos {
                    let persist = self.textures.get(&id).unwrap();
                    let mut texture_update_pass = frame.new_pass("ui texture update");
                    let texture = texture_update_pass.output_ref(
                        ImageDesc::sampled_2d(size[0], size[1], rhi::Format::R8G8B8A8_Srgb),
                        ImageUsage::transfer().persist(persist),
                    );

                    texture_update_pass.build(move |mut ctx| {
                        let egui::ImageData::Color(data) = update.image;
                        ctx.copy_to_image(texture, data.pixels.as_slice());
                    });
                    texture
                } else {
                    // Brand new texture
                    let mut texture_upload_pass = frame.new_pass("ui texture upload");
                    let persist = Persistent::new();
                    let texture = texture_upload_pass.output_ref(
                        ImageDesc::sampled_2d(size[0], size[1], rhi::Format::R8G8B8A8_Srgb),
                        ImageUsage::transfer().persist(&persist),
                    );

                    self.textures.insert(id, persist);

                    texture_upload_pass.build(move |mut ctx| {
                        let egui::ImageData::Color(data) = update.image;
                        ctx.copy_to_image(texture, data.pixels.as_slice())
                    });
                    texture
                };
                texture
            })
            .collect();

        let sampler = frame.sampler(&rhi::SamplerInfo::default());

        for prim in triangles {
            match prim.primitive {
                egui::epaint::Primitive::Mesh(mesh) => {
                    let egui::TextureId::Managed(id) = mesh.texture_id else {
                        panic!()
                    };
                    let texture = self.textures.get(&id).unwrap();
                    let texture = frame.get(texture);

                    let mut upload_pass = frame.new_pass("ui upload");

                    let vertex_buf = upload_pass.output_ref(
                        BufferDesc::upload(mesh.vertices.len() * size_of::<epaint::Vertex>()),
                        BufferUsage::write(),
                    );
                    let index_buf = upload_pass.output_ref(
                        BufferDesc::upload(mesh.indices.len() * size_of::<u32>()),
                        BufferUsage::write(),
                    );

                    upload_pass.build(move |mut ctx| {
                        ctx.copy_to_buffer(vertex_buf, mesh.vertices.as_slice());
                        ctx.copy_to_buffer(index_buf, mesh.indices.as_slice());
                    });
                    let swapchain_image = frame.swapchain_image();
                    let mut draw_pass = frame.new_pass("ui draw");
                    draw_pass.input_ref(vertex_buf, BufferUsage::read());
                    draw_pass.input_ref(index_buf, BufferUsage::index());
                    draw_pass.input_ref(window_image, ImageUsage::color_write());
                    draw_pass.input_ref(texture, ImageUsage::sampled());

                    let shader = &self.shader;
                    draw_pass.build(move |mut ctx| {
                        let vertex_buf = ctx.get(vertex_buf);
                        let texture = ctx.get(texture);

                        let push = EguiPush {
                            screen_size: screen_size_logical,
                            vertex: vertex_buf.ptr(),
                            image: CombinedImageSampler::new(texture, sampler),
                        };

                        let mut render_pass = ctx.render_pass(
                            &[Attachment {
                                image: window_image,
                                load: Load::Clear(0.0, 0.0, 0.0, 0.0),
                                store: true,
                            }],
                            None,
                            None,
                        );
                        let offset = [
                            prim.clip_rect.min.x as u32 * pixels_per_point as u32,
                            prim.clip_rect.min.y as u32 * pixels_per_point as u32,
                        ];
                        let extent = (prim.clip_rect.max - prim.clip_rect.min) * pixels_per_point;
                        let extent = [extent.x as u32, extent.y as u32];
                        render_pass.scissor(offset, extent);
                        shader.draw_indexed(&mut render_pass, &push, index_buf, 1);
                        drop(render_pass);
                        ctx.command_buffer.barrier(
                            rhi::Stage::ColorAttachmentOutput,
                            rhi::Stage::Transfer,
                            rhi::Hazard::None,
                        );
                        ctx.blit_image(window_image, swapchain_image);
                    });
                }
                egui::epaint::Primitive::Callback(_callback) => panic!("unsupported"),
            }
        }
    }
}
