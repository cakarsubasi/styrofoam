use std::fs::File;

use styro_rendergraph::{
    Attachment, Frame, Load,
    pass::GraphicsPipeline,
    resource::{ImageHandle, ImageUsage, Res},
};
use styro_rhi as rhi;

pub struct TriangleRenderer {
    shader: GraphicsPipeline<()>,
}

impl TriangleRenderer {
    pub fn new(device: &mut rhi::Device) -> Self {
        let mut spv = File::open("res/spirv/classic/triangle.spv").unwrap();
        let text = rhi::read_spv(&mut spv).unwrap();

        let shader = GraphicsPipeline::new(
            device,
            &rhi::ShaderIR {
                bytes: &text,
                entry: c"triangle_vert",
            },
            &rhi::ShaderIR {
                bytes: &text,
                entry: c"triangle_frag",
            },
            &rhi::RasterInfo {
                cull: rhi::Cull::NONE,
                color_formats: &[rhi::Format::R8G8B8A8_Unorm],
                ..Default::default()
            },
        );
        Self { shader }
    }

    pub fn run<'frame>(
        &'frame mut self,
        frame: &mut Frame<'_, 'frame>,
        render_target: Res<ImageHandle>,
    ) {
        let mut pass = frame.new_pass("Triangle");
        pass.input_ref(render_target, ImageUsage::color_write());

        pass.build(move |mut ctx| {
            let mut pass = ctx.render_pass(
                &[Attachment {
                    image: render_target,
                    load: Load::DontCare,
                    store: true,
                }],
                None,
                None,
            );
            self.shader.draw(&mut pass, &(), 3, 1);
        });
    }
}
