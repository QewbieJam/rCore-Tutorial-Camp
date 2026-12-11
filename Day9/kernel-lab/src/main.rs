mod cpu;
mod task;
mod trap;

use cpu::{Cpu, TrapContext};
use task::Task;
use trap::{trap_entry, trap_handler, trap_return};

fn main() {
    println!(
        "PRINT: size of TrapContext = {} Bytes",
        std::mem::size_of::<TrapContext>()
    );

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
    println!("PRINT: task1 pid={} ctx={:p}", t1.pid, t1.ctx_addr());
    println!("PRINT: task2 pid={} ctx={:p}", t2.pid, t2.ctx_addr());

    // ===== 单任务内核栈（M3 遗留，先用它跑 wire 循环）=====
    let kstack = [0u64; 512];
    let kstack_low_addr = kstack.as_ptr() as u64; // 最低地址（栈生长极限）
    let kstack_high_addr = kstack_low_addr + 4096; // 最高地址（物理栈底）
    cpu.sscratch = kstack_high_addr; // 内核初始 SP
    println!("PRINT: sscratch(内核初始 SP) = {:#x}", cpu.sscratch);

    let kstack_top = kstack_high_addr;
    let user_sp = 0x1000_0000u64;
    let mut pc = 0x1004u64;

    for round in 0..3 {
        cpu.scause = 8; // 来自 U 模式 ecall
        cpu.stval = 0;
        cpu.sepc = pc;
        cpu.sscratch = kstack_top;

        let slot = trap_entry(&mut cpu, user_sp);
        trap_handler(&mut cpu, slot);
        pc = trap_return(&mut cpu, slot);

        println!("PRINT: round {} -> 下次 pc = {:#x}", round, pc);
    }
}
