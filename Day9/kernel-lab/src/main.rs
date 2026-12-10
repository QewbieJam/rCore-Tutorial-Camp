mod cpu;
mod trap;

use cpu::{Cpu, TrapContext};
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

    println!(
        "PRINT: CPU a0: {}, sstatus: {:#x}, sepc: {:#x}",
        cpu.x[10], cpu.sstatus, cpu.sepc
    );

    // 4 KiB 内核栈
    let mut kstack = [0u64; 512];
    let base = 512 - 34;
    let ctx = cpu.save();
    kstack[base..base + 32].copy_from_slice(&ctx.x);
    kstack[base + 32] = ctx.sstatus;
    kstack[base + 33] = ctx.sepc;

    // sscratch 指向内核栈底（最高地址）
    let kstack_base = kstack.as_ptr() as u64;
    cpu.sscratch = kstack_base + 4096;
    println!("PRINT: Initialization, cpu.sscratch = {:#x}", cpu.sscratch);

    let kstack_top = cpu.sscratch;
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
