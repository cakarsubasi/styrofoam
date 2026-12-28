use styro_rhi::{self as rhi, traits::*, window::*};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalSize, Size},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    raw_window_handle::{HasDisplayHandle as _, HasWindowHandle as _},
    window::{Window, WindowAttributes, WindowId},
};

const FRAMES_IN_FLIGHT: u64 = 2;

#[derive(Default)]
enum App {
    Handles {
        // renderer handles
        window: Window,
        _device: rhi::Device,
        queue: rhi::Queue,
        swapchain: rhi::Swapchain,
        // render state
        semaphore: rhi::Semaphore,
        pipeline: rhi::Pipeline,
        frame_index: u64,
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

            let mut device = rhi::create_device(&rhi::DeviceCreateInfo {
                device_idx: 0,
                device_features: rhi::DeviceFeatures::default(),
                presentation: Some(display.into()),
            });
            let queue = device.create_queue(rhi::QueueType::Graphics, FRAMES_IN_FLIGHT as u32, 1);

            let window_data = unsafe { rhi::WindowSystemData::from_raw_handles(display, window_handle) };
            let surface_formats = device.enumerate_surface_formats(&window_data);
            let cond = |format: &SurfaceFormat| matches!(format.color_space, rhi::ColorSpace::SrgbNonlinear);
            let surface_format = surface_formats.into_iter().find(cond).expect("No SDR capable surface.");
            let swapchain = device
                .create_swapchain(
                    &queue,
                    &window_data,
                    &rhi::SwapchainInfo {
                        size: FRAMES_IN_FLIGHT as u32,
                        format: surface_format.format,
                        color_space: surface_format.color_space,
                        preferred_extent: [800, 600],
                    },
                )
                .unwrap();

            let semaphore = device.create_semaphore(0);

            let spv = include_bytes!(concat!(env!("OUT_DIR"), "/triangle.spv"));
            let text = rhi::read_spv(&mut std::io::Cursor::new(spv)).unwrap();
            let pipeline = unsafe {
                device.create_graphics_pipeline(
                    &rhi::ShaderIR { bytes: &text, entry: c"triangle_vert" },
                    &rhi::ShaderIR { bytes: &text, entry: c"triangle_frag" },
                    &rhi::RasterInfo { color_formats: &[surface_format.format], ..Default::default() },
                )
            };

            *self = App::Handles { window, _device: device, queue, swapchain, semaphore, pipeline, frame_index: 1 };
            if let App::Handles { window, .. } = &self {
                window.request_redraw();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let App::Handles { queue, swapchain, frame_index, semaphore, pipeline, window, .. } = self {
                    let command_pool = *frame_index % FRAMES_IN_FLIGHT;
                    if *frame_index > FRAMES_IN_FLIGHT {
                        semaphore.wait(*frame_index - FRAMES_IN_FLIGHT)
                    }
                    let swapchain_image = swapchain.acquire_next_image().unwrap();

                    let mut command_buffer = queue.begin_recording(command_pool as u32);
                    command_buffer.begin_presenting(swapchain_image);

                    command_buffer.begin_rendering(&rhi::RenderingInfo {
                        color_attachments: &[rhi::Attachment { image: swapchain_image, ..Default::default() }],
                        ..Default::default()
                    });
                    command_buffer.set_pipeline(&pipeline);
                    command_buffer.draw(&[], 3, 1);
                    command_buffer.end_rendering();

                    command_buffer.signal_after(rhi::Stage::BOTTOM_OF_PIPE, &semaphore, *frame_index);

                    unsafe { queue.submit(&[command_buffer]).unwrap() };
                    window.pre_present_notify();
                    swapchain.present(swapchain_image).unwrap();
                    *frame_index += 1;

                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    EventLoop::new()
        .unwrap()
        .run_app(&mut App::default())
        .expect("Failed to run app.");
}
