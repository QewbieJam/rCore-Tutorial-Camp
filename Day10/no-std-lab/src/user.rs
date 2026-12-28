
use core::arch::asm;
use crate::paging::{PA_USER_CODE, VA_USER_CODE, VA_USER_STACK};

pub const USER_STACK_TOP: usize = VA_USER_STACK + 0x1000;

const SPP_BIT: usize = 1 << 8;      // sstatus.SPP
const SUM_BIT: usize = 1 << 18;      // sstatus.SUM

const INSN_ECALL: u32 = 0x0000_0073;        // ecall = 0x0000_0073
const INSN_JAL_SELF: u32 = 0x0000_006f;     // j . = jail x0, 0 = 0x0000_006f

const USER_PROGRAM: [u32; 2] = [INSN_ECALL, INSN_JAL_SELF];


/// 把用户程序写到 PA_USER_CODE（走恒等映射访问物理内存）
pub fn load() {
    unsafe {
        let p = PA_USER_CODE as *mut u32;
        for (i, insn) in USER_PROGRAM.iter().enumerate() {
            p.add(i).write_volatile(*insn);
        }
    }
}


/// sret 进 U 模式
/// SPP 决定 sret 后的特权级
pub fn enter() -> ! {
    unsafe {
        asm!("csrs sstatus, {0}", in(reg) SPP_BIT);     // SPP = 0 → 回到 U 模式
        asm!("csrs sstatus, {0}", in(reg) SUM_BIT);     // SUM = 1 → S 可访问 U 页
        asm!("csrw sepc, {0}", in(reg) VA_USER_CODE);   // 返回地址 = 用户入口 
        asm!("mv sp, {0}", in(reg) USER_STACK_TOP);     // 用户栈顶
        asm!("sret");       // 特权级切换
    }
    unreachable!()
}