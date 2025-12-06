//! CPU Scheduler - Round-Robin with Priorities (MVP-002)

use spin::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    High = 2,
    Medium = 1,
    Low = 0,
}

pub type ProcessId = usize;

#[derive(Debug, Clone, Copy)]
pub struct Process {
    pub id: ProcessId,
    pub priority: Priority,
    pub state: ProcessState,
    // Future: register context, stack pointer, etc.
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProcessState {
    Ready,
    Running,
    Blocked,
}

const MAX_PROCESSES: usize = 64;

static SCHEDULER: Mutex<Scheduler> = Mutex::new(Scheduler {
    processes: [None; MAX_PROCESSES],
    current: None,
    next_pid: 1,
});

struct Scheduler {
    processes: [Option<Process>; MAX_PROCESSES],
    current: Option<ProcessId>,
    next_pid: ProcessId,
}

impl Scheduler {
    fn create_process(&mut self, priority: Priority) -> Result<ProcessId, &'static str> {
        for slot in self.processes.iter_mut() {
            if slot.is_none() {
                let pid = self.next_pid;
                self.next_pid += 1;
                
                *slot = Some(Process {
                    id: pid,
                    priority,
                    state: ProcessState::Ready,
                });
                
                return Ok(pid);
            }
        }
        Err("Process table full")
    }
    
    fn schedule_next(&mut self) -> Option<ProcessId> {
        // Simple round-robin for MVP
        // TODO: Priority-based scheduling
        
        let start = self.current.unwrap_or(0);
        
        for i in (start + 1)..MAX_PROCESSES {
            if let Some(proc) = &mut self.processes[i] {
                if proc.state == ProcessState::Ready {
                    proc.state = ProcessState::Running;
                    self.current = Some(proc.id);
                    return Some(proc.id);
                }
            }
        }
        
        // Wrap around
        for i in 0..=start {
            if let Some(proc) = &mut self.processes[i] {
                if proc.state == ProcessState::Ready {
                    proc.state = ProcessState::Running;
                    self.current = Some(proc.id);
                    return Some(proc.id);
                }
            }
        }
        
        None
    }
}

pub fn init() {
    // Scheduler initialized
}

pub fn create_process(priority: Priority) -> Result<ProcessId, &'static str> {
    SCHEDULER.lock().create_process(priority)
}

pub fn schedule() -> Option<ProcessId> {
    SCHEDULER.lock().schedule_next()
}

pub fn yield_cpu() {
    // Future: trigger context switch
}
