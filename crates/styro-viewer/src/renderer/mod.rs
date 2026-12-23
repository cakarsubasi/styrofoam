use styro_rendergraph::RenderGraph;
use winit::raw_window_handle::RawDisplayHandle;
use winit::raw_window_handle::RawWindowHandle;

use crate::renderer::triangle::TriangleRenderer;
use crate::renderer::ui::UiData;
use crate::renderer::ui::UiRenderer;

pub mod triangle;
pub mod ui;

pub struct Renderer2 {
    render_graph: RenderGraph,

    persistent_renderers: PersistentRenderers,
}

impl Renderer2 {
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

        self.persistent_renderers
            .triangle
            .run(&mut frame, swapchain_image);

        frame.run();
    }
}

pub struct PersistentRenderers {
    triangle: TriangleRenderer,
    _ui: UiRenderer,
}
