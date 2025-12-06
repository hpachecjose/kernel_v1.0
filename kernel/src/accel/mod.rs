//! Accelerator Manager - GPU/NPU Scheduling (F-003, MVP-009, MVP-010)

use spin::Mutex;

pub type AccelId = usize;
pub type AccelSlot = usize;

#[derive(Debug, Clone, Copy)]
pub struct AccelInfo {
    pub name: [u8; 32],
    pub device_type: DeviceType,
    pub compute_units: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeviceType {
    GPU,
    NPU,
    FPGA,
    Simulator,
}

#[derive(Debug, Clone, Copy)]
pub struct Quota {
    pub max_time_ms: u64,
    pub max_memory_mb: u64,
}

struct Accelerator {
    info: AccelInfo,
    in_use: bool,
    current_process: Option<usize>,
    usage_time_ms: u64,
}

const MAX_ACCELERATORS: usize = 16;

static ACCEL_MGR: Mutex<AccelManager> = Mutex::new(AccelManager {
    devices: [None; MAX_ACCELERATORS],
    next_id: 0,
});

struct AccelManager {
    devices: [Option<Accelerator>; MAX_ACCELERATORS],
    next_id: AccelId,
}

impl AccelManager {
    fn register(&mut self, info: AccelInfo) -> Result<AccelId, &'static str> {
        for (i, slot) in self.devices.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(Accelerator {
                    info,
                    in_use: false,
                    current_process: None,
                    usage_time_ms: 0,
                });
                return Ok(i);
            }
        }
        Err("Accelerator table full")
    }
    
    fn request(&mut self, id: AccelId, _quota: Quota) -> Result<AccelSlot, &'static str> {
        let device = self.devices.get_mut(id)
            .and_then(|d| d.as_mut())
            .ok_or("Invalid accelerator ID")?;
        
        if device.in_use {
            return Err("Accelerator busy");
        }
        
        device.in_use = true;
        device.current_process = Some(0); // TODO: get current PID
        
        Ok(id)
    }
    
    fn release(&mut self, slot: AccelSlot) -> Result<(), &'static str> {
        let device = self.devices.get_mut(slot)
            .and_then(|d| d.as_mut())
            .ok_or("Invalid accelerator slot")?;
        
        device.in_use = false;
        device.current_process = None;
        
        Ok(())
    }
}

pub fn init() {
    // Register simulator device for MVP
    let sim_info = AccelInfo {
        name: *b"NPU Simulator\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        device_type: DeviceType::Simulator,
        compute_units: 8,
    };
    
    let _ = ACCEL_MGR.lock().register(sim_info);
}

pub fn register_accelerator(info: AccelInfo) -> Result<AccelId, &'static str> {
    ACCEL_MGR.lock().register(info)
}

pub fn request_accel(id: AccelId, quota: Quota) -> Result<AccelSlot, &'static str> {
    ACCEL_MGR.lock().request(id, quota)
}

pub fn release_accel(slot: AccelSlot) -> Result<(), &'static str> {
    ACCEL_MGR.lock().release(slot)
}
