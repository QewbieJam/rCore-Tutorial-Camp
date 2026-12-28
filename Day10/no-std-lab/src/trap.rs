use core::arch::asm;
use crate::sbi::{print, print_hex, print_num, sbi_shutdown};


#[repr(C)]
struct TrapContext {
    x: [usize; 32],
    sstatus: usize,
    sepc: usize,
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
        13 => "load page fault",
        _ => "others",
    }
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
        sbi_shutdown();
    }


    let half = unsafe { *(cx.sepc as *const u16) } as usize;
    let len = if half & 0b11 == 0b11 { 4 } else { 2 };
    cx.sepc += len;
}
