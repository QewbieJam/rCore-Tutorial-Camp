// trap 的三个阶段：进入 / 处理 / 返回
use crate::cpu::{Cpu, TrapContext, CTX_U64};
use crate::task::Scheduler;

// __alltraps 的前半段：换栈 + 保存现场
pub unsafe fn trap_entry(cpu: &mut Cpu, user_sp: u64) -> *mut TrapContext {
    // ① csrrw sp, sscratch, sp
    let mut sp = cpu.sscratch;
    cpu.sscratch = user_sp;

    // ② addi sp, sp, -34*8
    sp -= (CTX_U64 * 8) as u64;

    // ③ 34 条 sd
    let slot = sp as *mut TrapContext;
    unsafe { slot.write(cpu.save()) };
    slot
}

pub fn trap_handler(cpu: &mut Cpu, slot: *mut TrapContext, sched: &mut Scheduler) {
    let mut ctx = unsafe { slot.read() };
    println!(
        "[ TRAP ] sepc = {:#x}, scause = {:#x}, stval = {:#x}",
        ctx.sepc, cpu.scause, cpu.stval
    );

    match cpu.scause {
        5 => {
            sched.ticks += 1;
            if sched.ticks >= 3 {
                println!("[timer] {} ticks used up, switching", sched.ticks);
                sched.switch();     // 内部 ticks 置零
            } else {
                println!("[timer] {}/3 tick(s) keep going", sched.ticks);
            }

            println!("[timer] TIME Reached, Switching...");
            
        }
        8 => {
            println!("PRINT: System Call, sepc += 4");
            ctx.sepc += 4; // 跳过已经完成的 ecall
            unsafe { slot.write(ctx) };
        }
        12 | 13 | 15 => {
            println!("ERROR: Page Fault");
        }
        _ => {
            panic!("ERROR: Unsupported scause: {:#x}", cpu.scause);
        }
    }
}

// __restore + sret
pub fn trap_return(cpu: &mut Cpu, slot: *mut TrapContext) -> u64 {
    let ctx = unsafe { slot.read() };
    cpu.restore(&ctx);

    // __restore 里的 csrrw sp, sscratch, sp：把 sscratch 换回"新任务"的内核栈底
    // 现场起点是 slot，栈底 = slot + 272
    cpu.sscratch = slot as u64 + (CTX_U64 * 8) as u64;

    let pc = cpu.sepc; // sret: pc <- sepc
    println!("SYSINFO: trap_return, pc = {:#x}", pc);
    pc
}
