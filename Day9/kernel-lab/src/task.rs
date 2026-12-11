
use crate::cpu::{TrapContext, CTX_U64};

pub struct Task {
    pub pid: u32,
    pub kstack: Box<[u64]>,
    pub sepc: u64,
}

impl Task {
    pub fn new(pid: u32, sepc: u64) -> Self {
        Task {
            pid,
            kstack: vec![0u64; 512].into_boxed_slice(),
            sepc,
        }
    }
    #[allow(dead_code)] // M4-2 会用到
    pub fn sepc(&self) -> u64 {
        self.sepc
    }

    pub fn ctx_addr(&self) -> *mut TrapContext {
        let top = self.kstack.as_ptr() as u64 + 512 * 8;
        (top - (CTX_U64 * 8) as u64) as *mut TrapContext
    }

    // 当前任务内核栈的栈底（最高地址）
    pub fn stack_top(&self) -> u64 {
        self.kstack.as_ptr() as u64 + 512 * 8
    }
}