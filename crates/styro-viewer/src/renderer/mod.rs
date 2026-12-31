use styro_rendergraph::Attachment;
use styro_rendergraph::Load;
use styro_rendergraph::RenderGraph;
use styro_rendergraph::resource::ImageUsage;
use styro_rhi as rhi;
use styro_shader_tools::ShaderLib;
use winit::raw_window_handle::RawDisplayHandle;
use winit::raw_window_handle::RawWindowHandle;

use crate::renderer::ray_canvas::RayCanvas;
use crate::renderer::triangle::TriangleRenderer;
use crate::renderer::ui::UiData;
use crate::renderer::ui::UiRenderer;

pub mod ray_canvas;
pub mod triangle;
pub mod ui;

pub struct Renderer {
    render_graph: RenderGraph,
    persistent_renderers: PersistentRenderers,
}

impl Renderer {
    pub fn new(raw_display_handle: RawDisplayHandle, raw_window_handle: RawWindowHandle) -> Self {
        let mut render_graph = RenderGraph::new(raw_display_handle, raw_window_handle);

        let shader_lib = ShaderLib::new("res/shaders".into());
        let device = render_graph.device_mut();
        let render_target_format = rhi::Format::B8G8R8A8_Unorm;
        let persistent_renderers = PersistentRenderers {
            _ui: UiRenderer::new(device),
            _triangle: TriangleRenderer::new(device),
            _canvas: RayCanvas::new(device, render_target_format, &shader_lib),
        };

        Self {
            render_graph,
            persistent_renderers,
        }
    }

    pub fn run(&mut self, ui_data: UiData) {
        let mut frame = self.render_graph.new_frame();

        let swapchain_image = frame.swapchain_image();

        let mut frame_buffer_pass = frame.new_pass("create frame buffer");
        let physical_view_size_x = ui_data.screen_size_logical[0] * ui_data.pixels_per_point;
        let physical_view_size_y = ui_data.screen_size_logical[1] * ui_data.pixels_per_point;

        let render_target = swapchain_image;
        frame_buffer_pass.input_ref(render_target, ImageUsage::color_write());
        //let render_target = frame_buffer_pass.output_ref(
        //    ImageDesc::color_attachment(
        //        physical_view_size_x as u32,
        //        physical_view_size_y as u32,
        //        styro_rhi::SampleCount::X1,
        //        styro_rhi::Format::R8G8B8A8_Unorm,
        //    ),
        //    ImageUsage::color_write(),
        //);
        frame_buffer_pass.build(move |mut ctx| {
            let _ = ctx.render_pass(
                &[Attachment {
                    image: render_target,
                    load: Load::Clear(0.1, 0.1, 0.1, 0.0),
                    store: true,
                }],
                None,
                None,
            );
        });

        self.persistent_renderers
            ._canvas
            .run(&mut frame, render_target);

        //self.persistent_renderers
        //    ._ui
        //    .run(&mut frame, render_target, ui_data);

        if render_target != swapchain_image {
            let mut copy_to_swapchain = frame.new_pass("copy to swapchain");
            copy_to_swapchain.input_ref(render_target, ImageUsage::transfer_read());
            copy_to_swapchain.input_ref(swapchain_image, ImageUsage::transfer_write());

            copy_to_swapchain.build(move |mut ctx| {
                ctx.blit_image(render_target, swapchain_image);
            });
        }
        frame.run();
    }
}

pub struct PersistentRenderers {
    _triangle: TriangleRenderer,
    _canvas: RayCanvas,
    _ui: UiRenderer,
}
