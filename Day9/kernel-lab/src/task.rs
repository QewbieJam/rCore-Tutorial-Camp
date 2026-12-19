use std::collections::VecDeque;
use crate::cpu::{TrapContext, CTX_U64};


pub struct Scheduler {
    pub ready: VecDeque<Task>,
    pub current: Option<Task>,
    pub ticks: u32,     // ticks 计数
}

impl Scheduler {
    pub fn new() -> Self {
        Scheduler {
            ready: VecDeque::new(),
            current: None,
            ticks: 0,
        }
    }
    pub fn spawn(&mut self, t: Task){
        self.ready.push_back(t);
    } 
    
    pub fn switch(&mut self) {
        self.ticks = 0;
        // ① 把"正在跑的任务"摘下来，放回队尾
        if let Some(cur) = self.current.take() {
            self.ready.push_back(cur);
        }
        // ② 从队头取下一个，成为新的"正在跑"
        self.current = self.ready.pop_front();
    }
}


pub struct Task {
    pub pid: u32,           // 4 B + 4 B(padding)
    pub kstack: Box<[u64]>,     // 16 B( ptr + len )
}

impl Task {
    pub fn new(pid: u32, sepc: u64) -> Self {
        let t = Task {
            pid,
            // 把 Vec<u64> 变成 Box<[u64]> 的胖指针
            kstack: vec![0u64; 512].into_boxed_slice(),
        };
        // 将初始现场写入 GPR
        unsafe {
            t.ctx_addr().write(TrapContext {
                x: [0; 32],
                sstatus: 0x2,
                sepc,
            });
        }
        t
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