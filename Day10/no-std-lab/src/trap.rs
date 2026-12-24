use core::arch::asm;
use crate::sbi::{print, print_hex, print_num, shutdown};

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: usize,
    pub sepc: usize,
}

fn read_scause() -> usize {
    let v: usize;
    unsafe { asm!("csrr {0}, scause", out(reg) v) };
    v
}

fn scause_name(scause: usize) -> &'static str {
    match scause {
        2 => "illegal instruction",
        3 => "breakpoint",
        8 => "ecall from U",
        12 => "instruction page fault",
        13 => "load page fault",
        15 => "store page fault",
        _ => "unknown",
    }
}

fn instr_len(sepc: usize) -> usize {
    let half = unsafe { *(sepc as *const u16) } as usize;
    if half & 0b11 == 0b11 { 4 } else { 2 }
}

#[no_mangle]
extern "C" fn trap_handler(cx: &mut TrapContext) {
    let scause = read_scause();
    print("      trap: scause=");
    print_num(scause);
    print(" (");
    print(scause_name(scause));
    print(") sepc=");
    print_hex(cx.sepc);
    print("\n");

    if scause == 8 {
        print("      -> 系统调用演示结束\n");
        shutdown();
    }

    cx.sepc += instr_len(cx.sepc);
}
