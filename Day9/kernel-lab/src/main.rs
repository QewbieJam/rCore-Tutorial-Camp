mod cpu;
mod task;
mod trap;

use cpu::{Cpu, TrapContext};
use task::Task;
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

    // ===== M4-1: 两个任务，各自的内核栈 / TrapContext 地址 =====
    let t1 = Task::new(1, 0x1004);
    let t2 = Task::new(2, 0x2004);


    // ===== M4-2: 
    cpu.sscratch = t1.stack_top();
    let kstack_top = t1.stack_top();
    println!("PRINT: sscratch = {:#x}, t1.ctx_addr() = {:#x}", kstack_top, t1.ctx_addr() as u64);


    let user_sp = 0x1000_0000u64;
    let mut pc = 0x1004u64;

    for round in 0..3 {
        cpu.scause = 8; // 来自 U 模式 ecall
        cpu.stval = 0;
        cpu.sepc = pc;
        cpu.sscratch = kstack_top;

        let slot = unsafe { trap_entry(&mut cpu, user_sp) };
        trap_handler(&mut cpu, slot);
        pc = trap_return(&mut cpu, slot);

        // println!("PRINT: round {} -> next pc = {:#x}", round, pc);
    }
}
