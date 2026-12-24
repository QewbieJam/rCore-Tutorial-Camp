use core::arch::asm;
use crate::sbi::print;


#[repr(C)]
struct TrapContext {
    x: [usize; 32],
    sstatus: usize,
    sepc: usize,
}


pub fn read_scause() -> usize {
    let v: usize;
    unsafe { asm!("csrr {0}, scause", out(reg) v) };
    v
}


#[no_mangle]
extern "C" fn trap_handler(cx: &mut TrapContext) {
    let scause = read_scause();
    print("[WARN] TRAP scause = ");
    print(match scause {
        3 => "breakpoint",
        2 => "illegal instruction",
        13 => "load page fault",
        _ => "others",
    });
    print("\n");

    let half = unsafe { *(cx.sepc as *const u16) } as usize;
    let len = if half & 0b11 == 0b11 { 4 } else { 2 };
    cx.sepc += len;
}
