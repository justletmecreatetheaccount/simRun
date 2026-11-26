use pollster::FutureExt;
use wgpu::{
    Adapter, Backends, Device, DeviceDescriptor, InstanceDescriptor, Queue, RequestAdapterOptions,
    Trace,
};

pub struct Gpu {
    adapter: Adapter,
    device: Device,
    queue: Queue,
}

impl Gpu {
    pub fn new() -> Gpu {
        let instance = wgpu::Instance::new(InstanceDescriptor {
            backends: Backends::PRIMARY,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: Default::default(),
                compatible_surface: None,
                apply_limit_buckets: Default::default(),
            })
            .block_on()
            .expect("No compatible Adapter, cry");

        println!("Chosan adapah : {:?}", adapter.get_info());

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: Some("HighPower Rendering Device"),
                required_features: Default::default(), // No f64 because of poor support
                required_limits: wgpu::Limits {
                    max_storage_buffers_per_shader_stage: 50,
                    ..wgpu::Limits::default() // or use_wgpu_defaults(backend)
                },
                experimental_features: Default::default(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                trace: Trace::Off,
            })
            .block_on()
            .expect("Can't create a Device and Queue, don't know how that could happen");

        Gpu {
            adapter,
            device,
            queue,
        }
    }

    pub fn adapter(&self) -> &Adapter {
        &self.adapter
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn queue(&self) -> &Queue {
        &self.queue
    }
}
