use super::*;
use pollster::block_on;
use wgpu::{
    Device, DeviceDescriptor, DownlevelFlags, Features, Instance, InstanceDescriptor, Limits,
    MemoryHints, Queue, RequestAdapterOptions, Trace, include_wgsl,
};

#[derive(Getters)]
pub struct ComputeQueueHolder {
    #[getset(get = "pub")]
    device: Device,
    #[getset(get = "pub")]
    queue: Queue,
}

impl ComputeQueueHolder {
    pub fn new() -> Option<Self> {
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle());

        let adapter = block_on(instance.request_adapter(&RequestAdapterOptions::default()))
            .map_err(|e| error!("{e}"))
            .ok()?;

        let o = adapter.get_downlevel_capabilities();
        if !o.flags.contains(DownlevelFlags::COMPUTE_SHADERS) {
            error!("compute_shaders unsupported");
            return None;
        }

        let device_descriptor = DeviceDescriptor {
            label: None,
            required_features: Features::empty(),
            required_limits: Limits::downlevel_defaults(),
            memory_hints: MemoryHints::MemoryUsage,
            trace: Trace::Off,
            ..Default::default()
        };
        block_on(adapter.request_device(&device_descriptor))
            .map_err(|e| error!("{e}"))
            .map(|(device, queue)| Self { device, queue })
            .ok()
    }
}
