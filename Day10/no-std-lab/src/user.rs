use core::arch::asm;
use crate::paging::{PA_USER_CODE, USER_STACK_TOP, VA_USER_CODE};

const SPP_BIT: usize = 1 << 8;   // sstatus.SPP
const SUM_BIT: usize = 1 << 18;  // sstatus.SUM

const INSN_ECALL: u32 = 0x0000_0073;
const INSN_JAL_SELF: u32 = 0x0000_006f;
const USER_PROGRAM: [u32; 2] = [INSN_ECALL, INSN_JAL_SELF];

/// 把用户程序写到 PA_USER_CODE（通过恒等映射访问）
pub fn load() {
    unsafe {
        let p = PA_USER_CODE as *mut u32;
        for (i, insn) in USER_PROGRAM.iter().enumerate() {
            p.add(i).write_volatile(*insn);
        }
    }
}

/// sret 进入 U 模式：entry 为用户入口，user_sp 为用户栈顶
pub fn enter() -> ! {
    unsafe {
        asm!("csrc sstatus, {0}", in(reg) SPP_BIT);   // SPP=0 -> 回 U
        asm!("csrs sstatus, {0}", in(reg) SUM_BIT);   // SUM=1 -> S 可写 U 页
        asm!("csrw sepc, {0}", in(reg) VA_USER_CODE);
        asm!("mv sp, {0}", in(reg) USER_STACK_TOP);
        asm!("sret");
    }
    unreachable!()
}
