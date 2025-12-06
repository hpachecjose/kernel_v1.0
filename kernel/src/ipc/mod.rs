//! Inter-Process Communication with Zero-Copy (F-006, F-002)

use spin::Mutex;
use crate::memory::BufferHandle;

pub type ChannelId = usize;

#[derive(Debug, Clone, Copy)]
pub struct Message {
    pub sender: usize,
    pub buffer: Option<BufferHandle>,
    pub data: u64,
}

#[derive(Debug)]
struct Channel {
    messages: [Option<Message>; 16],
    read_idx: usize,
    write_idx: usize,
    count: usize,
}

const MAX_CHANNELS: usize = 64;

static IPC: Mutex<IpcManager> = Mutex::new(IpcManager {
    channels: [None; MAX_CHANNELS],
    next_id: 1,
});

struct IpcManager {
    channels: [Option<Channel>; MAX_CHANNELS],
    next_id: ChannelId,
}

impl IpcManager {
    fn create_channel(&mut self) -> Result<ChannelId, &'static str> {
        for (i, slot) in self.channels.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(Channel {
                    messages: [None; 16],
                    read_idx: 0,
                    write_idx: 0,
                    count: 0,
                });
                return Ok(i);
            }
        }
        Err("Channel table full")
    }
    
    fn send(&mut self, channel_id: ChannelId, msg: Message) -> Result<(), &'static str> {
        let channel = self.channels.get_mut(channel_id)
            .and_then(|c| c.as_mut())
            .ok_or("Invalid channel")?;
        
        if channel.count >= 16 {
            return Err("Channel full");
        }
        
        channel.messages[channel.write_idx] = Some(msg);
        channel.write_idx = (channel.write_idx + 1) % 16;
        channel.count += 1;
        
        Ok(())
    }
    
    fn receive(&mut self, channel_id: ChannelId) -> Result<Message, &'static str> {
        let channel = self.channels.get_mut(channel_id)
            .and_then(|c| c.as_mut())
            .ok_or("Invalid channel")?;
        
        if channel.count == 0 {
            return Err("Channel empty");
        }
        
        let msg = channel.messages[channel.read_idx]
            .take()
            .ok_or("Message slot empty")?;
        
        channel.read_idx = (channel.read_idx + 1) % 16;
        channel.count -= 1;
        
        Ok(msg)
    }
}

pub fn init() {
    // IPC system initialized
}

/// Create a new IPC channel
/// Target: <20µs roundtrip latency
pub fn create_channel() -> Result<ChannelId, &'static str> {
    IPC.lock().create_channel()
}

pub fn send_message(channel: ChannelId, msg: Message) -> Result<(), &'static str> {
    IPC.lock().send(channel, msg)
}

pub fn receive_message(channel: ChannelId) -> Result<Message, &'static str> {
    IPC.lock().receive(channel)
}
