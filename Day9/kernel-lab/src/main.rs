mod cpu;
mod task;
mod trap;

use cpu::{Cpu, TrapContext};
use task::Task;
use crate::task::Scheduler;
use trap::{trap_entry, trap_handler, trap_return};

fn main() {

    let mut cpu = Cpu {
        x: [0; 32],
        sstatus: 0x2, // SIE
        sepc: 0x1004, // 假设的随机值
        scause: 0,
        stval: 0,
        sscratch: 0,
    };
    cpu.x[10] = 42;


    let user_sp = 0x1000_0000u64;
    let mut sched = Scheduler::new();
    sched.spawn(Task::new(1, 0x1004));
    sched.spawn(Task::new(2, 0x2004));
    sched.switch();


    for round in 0..6 {

        // 1.当前任务发送时钟中断
        let (pid, top, sepc) = {
            let cur = sched.current.as_ref().unwrap();
            let sepc = unsafe { (*cur.ctx_addr()).sepc };
            (cur.pid, cur.stack_top(), sepc)
        };
        cpu.sepc = sepc;
        cpu.scause = 5;
        cpu.stval = 0;
        cpu.sscratch = top;

        // 2. 进内核、换任务、恢复
        let slot = unsafe { trap_entry(&mut cpu, user_sp) };
        trap_handler(&mut cpu, slot, &mut sched);
        let next = sched.current.as_ref().unwrap().ctx_addr();
        let pc = trap_return(&mut cpu, next);
        
        println!("PRINT: round {} | pid original = {} | pid switch = {} | pc = {:#x} ",
                    round, pid, sched.current.as_ref().unwrap().pid, pc 
        );
    }

    
    
}
