use styro_rhi::{self as rhi, traits::*, window::*};
use winit::{application::*, dpi::*, event::WindowEvent, event_loop::*, raw_window_handle::*, window::*};

const FRAMES_IN_FLIGHT: u64 = 2;

#[derive(Default)]
enum App {
    Handles {
        window: Window,
        _device: rhi::Device,
        queue: rhi::Queue,
        swapchain: rhi::Swapchain,
        semaphore: rhi::Semaphore,
        pipeline: rhi::Pipeline,
        frame_idx: u64,
    },
    #[default]
    Uninitialized,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if matches!(self, App::Uninitialized) {
            let window_size = Size::Physical(PhysicalSize { width: 800, height: 600 });
            let attributes = WindowAttributes::default().with_inner_size(window_size);
            let window = event_loop.create_window(attributes).expect("Unable to create window");
            let display = event_loop.display_handle().expect("No display handle").as_raw();
            let window_handle = window.window_handle().expect("No window handle").as_raw();

            let info = rhi::DeviceCreateInfo { presentation: Some(display.into()), ..Default::default() };
            let device = rhi::create_device(&info);
            let queue = device.create_queue(rhi::QueueType::Graphics, FRAMES_IN_FLIGHT as u32, 1);

            let window_data = unsafe { rhi::WindowSystemData::from_raw_handles(display, window_handle) };
            let surface_format = device.enumerate_surface_formats(&window_data)[0];
            let info = rhi::SwapchainInfo { size: FRAMES_IN_FLIGHT as u32, surface_format, preferred_extent: [800, 600] };
            let swapchain = device.create_swapchain(&queue, &window_data, &info).unwrap();

            let semaphore = device.create_semaphore(0);

            let spv = include_bytes!(concat!(env!("OUT_DIR"), "/triangle.spv"));
            let text = rhi::read_spv(&mut std::io::Cursor::new(spv)).unwrap();
            let vert = rhi::ShaderIR { bytes: &text, entry: c"triangle_vert" };
            let frag = rhi::ShaderIR { bytes: &text, entry: c"triangle_frag" };
            let info = rhi::RasterInfo { color_formats: &[surface_format.format], ..Default::default() };
            let pipeline = unsafe { device.create_graphics_pipeline(&vert, &frag, &info) };

            window.request_redraw();
            *self = App::Handles { window, _device: device, queue, swapchain, semaphore, pipeline, frame_idx: 1 };
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let App::Handles { queue, swapchain, frame_idx, semaphore, pipeline, window, .. } = self {
                    if *frame_idx > FRAMES_IN_FLIGHT {
                        semaphore.wait(*frame_idx - FRAMES_IN_FLIGHT)
                    }
                    let swapchain_image = swapchain.acquire_next_image().unwrap();

                    let mut command_buffer = queue.begin_recording((*frame_idx % FRAMES_IN_FLIGHT) as u32);
                    command_buffer.begin_presenting(swapchain_image);

                    let attachments = [rhi::Attachment { image: swapchain_image, ..Default::default() }];
                    command_buffer.begin_rendering(&rhi::RenderingInfo { color_attachments: &attachments, ..Default::default() });
                    command_buffer.set_pipeline(&pipeline);
                    command_buffer.draw(&[], 3, 1);
                    command_buffer.end_rendering();

                    command_buffer.signal_after(rhi::Stage::BOTTOM_OF_PIPE, &semaphore, *frame_idx);

                    unsafe { queue.submit(&[command_buffer]).unwrap() };
                    swapchain.present(swapchain_image).unwrap();
                    *frame_idx += 1;

                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}
fn main() {
    EventLoop::new().unwrap().run_app(&mut App::default()).expect("Failed to run app.");
}
