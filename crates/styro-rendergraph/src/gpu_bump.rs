use styro_rhi as rhi;
use styro_rhi::traits::*;

pub struct GpuBump {
    ptr: rhi::GpuPtr,
    host: *mut u8,
    pos: usize,
    cap: usize,
}

impl GpuBump {
    pub fn new(device: &mut rhi::Device, cap: usize) -> Self {
        let ptr = device.create_buffer(&rhi::BufferInfo {
            memory: rhi::Memory::Upload,
            size: cap as u64,
            usage: rhi::BufferUsage::General,
        });
        let host = device.buffer_host_addr(ptr);

        Self {
            ptr,
            host,
            pos: 0,
            cap: cap,
        }
    }

    pub fn reset(&mut self) {
        self.pos = 0;
    }

    pub fn bump(&mut self, data: &[u8]) -> rhi::GpuPtr {
        assert!(self.pos + data.len() < self.cap);

        unsafe {
            self.host
                .byte_add(self.pos)
                .copy_from_nonoverlapping(data.as_ptr(), data.len());
        }

        let mut ptr = self.ptr;
        ptr.offset = self.pos as u32;
        ptr.size = data.len() as u32;
        self.pos += data.len();
        ptr
    }
}
