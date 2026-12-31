use bytemuck::NoUninit;
use styro_rendergraph::{
    Attachment, Frame,
    Load::Load,
    pass::GraphicsPipeline,
    resource::{BufferDesc, BufferUsage, GpuPtr, ImageHandle, ImageUsage, Persistent, Res},
};
use styro_rhi as rhi;
use styro_shader_tools::ShaderLib;

#[derive(Clone, Copy, NoUninit)]
#[repr(C)]
struct Ubo {
    // `w` is padding, to match the 16 byte vector alignment in canvas.slang
    camera_pos: [f32; 4],
    camera_look_at: [f32; 4],
    camera_up: [f32; 4],
}

impl Default for Ubo {
    fn default() -> Self {
        Self {
            camera_pos: [2.0, 1.5, 2.0, 0.0],
            camera_look_at: [0.0, 0.5, 0.0, 0.0],
            camera_up: [0.0, 1.0, 0.0, 0.0],
        }
    }
}

#[derive(Clone, Copy, NoUninit)]
#[repr(C)]
struct Push {
    ubo: GpuPtr<Ubo>,
}

pub struct RayCanvas {
    shader: GraphicsPipeline<Push>,
    accumulation: Persistent<ImageHandle>,
}

impl RayCanvas {
    pub fn new(
        device: &mut rhi::Device,
        render_target_format: rhi::Format,
        lib: &ShaderLib,
    ) -> Self {
        let shader = lib.shader("2d/canvas").unwrap();
        let bytes = bytemuck::cast_slice(&shader.as_ref().text);
        let shader = GraphicsPipeline::new(
            device,
            &styro_rhi::ShaderIR {
                bytes,
                entry: c"vertMain",
            },
            &styro_rhi::ShaderIR {
                bytes,
                entry: c"fragMain",
            },
            &rhi::RasterInfo {
                cull: styro_rhi::Cull::CW,
                color_formats: &[render_target_format, render_target_format],
                ..Default::default()
            },
        );
        let accumulation = Persistent::new();
        Self {
            shader,
            accumulation,
        }
    }

    pub fn run<'frame>(
        &'frame mut self,
        frame: &mut Frame<'_, 'frame>,
        render_target: Res<ImageHandle>,
    ) {
        let mut pass = frame.new_pass("Fullscreen quad update UBO");
        let ubo = pass.output_ref(
            BufferDesc::upload(size_of::<Ubo>()),
            BufferUsage::host_write(),
        );
        pass.build(move |mut ctx| {
            ctx.copy_to_buffer(ubo, &[Ubo::default()]);
        });

        let desc = frame.get_desc(render_target);
        let mut pass = frame.new_pass("Fullscreen quad");
        pass.input_ref(render_target, ImageUsage::color_write());
        let accumulation =
            pass.output_ref(desc, ImageUsage::color_write().persist(&self.accumulation));
        pass.input_ref(ubo, BufferUsage::shader_read());

        pass.build(move |mut ctx| {
            let ubo = ctx.get(ubo);
            let mut pass = ctx.render_pass(
                &[
                    Attachment {
                        image: render_target,
                        load: Load,
                        store: true,
                    },
                    Attachment {
                        image: accumulation,
                        load: Load,
                        store: true,
                    },
                ],
                None,
                None,
            );
            self.shader.draw(&mut pass, &Push { ubo: ubo.ptr() }, 6, 1);
        });
    }
}
