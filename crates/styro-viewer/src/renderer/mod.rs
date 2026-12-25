use styro_rendergraph::RenderGraph;
use styro_rendergraph::resource::ImageDesc;
use styro_rendergraph::resource::ImageUsage;
use winit::raw_window_handle::RawDisplayHandle;
use winit::raw_window_handle::RawWindowHandle;

use crate::renderer::triangle::TriangleRenderer;
use crate::renderer::ui::UiData;
use crate::renderer::ui::UiRenderer;

pub mod triangle;
pub mod ui;

pub struct Renderer {
    render_graph: RenderGraph,
    persistent_renderers: PersistentRenderers,
}

impl Renderer {
    pub fn new(raw_display_handle: RawDisplayHandle, raw_window_handle: RawWindowHandle) -> Self {
        let mut render_graph = RenderGraph::new(raw_display_handle, raw_window_handle);

        let persistent_renderers = PersistentRenderers {
            _ui: UiRenderer::new(render_graph.device_mut()),
            triangle: TriangleRenderer::new(render_graph.device_mut()),
        };

        Self {
            render_graph,
            persistent_renderers,
        }
    }

    pub fn run(&mut self, _ui_data: UiData) {
        let mut frame = self.render_graph.new_frame();

        let swapchain_image = frame.swapchain_image();

        let mut frame_buffer_pass = frame.new_pass("create frame buffer");
        let render_target = frame_buffer_pass.output_ref(
            ImageDesc::sampled_2d(1600, 800, styro_rhi::Format::R8G8B8A8_Unorm),
            ImageUsage::transfer(),
        );
        frame_buffer_pass.build(|_| {});

        self.persistent_renderers
            ._ui
            .run(&mut frame, render_target, _ui_data);

        //let mut copy_to_swapchain = frame.new_pass("copy to swapchain");
        //copy_to_swapchain.input_ref(render_target, ImageUsage::transfer());

        //copy_to_swapchain.build(move |mut ctx| {
        //    ctx.blit_image(render_target, swapchain_image);
        //});
        frame.run();
    }
}

pub struct PersistentRenderers {
    triangle: TriangleRenderer,
    _ui: UiRenderer,
}
