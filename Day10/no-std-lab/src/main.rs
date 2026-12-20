#![no_std]
#![no_main]


use core::arch::{global_asm, asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;


global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("trap.asm"));



struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            sbi_putchar(b);
        }
        Ok(())
    }
}


extern "C" {
    fn trap_entry();
}


fn sbi_putchar(c: u8) {
    unsafe {
        asm!("ecall", in("a7") 1usize, in("a0") c as usize, clobber_abi("C"));
    }
}


fn print(s: &str) {
    for b in s.bytes() {
        sbi_putchar(b);
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(Console, "[PANIC] {}", info);
    sbi_shutdown();
}


fn sbi_shutdown() -> ! {
    unsafe {
        asm!("ecall", in("a7") 8usize, options(noreturn));
    }
}

#[no_mangle]
extern "C" fn trap_handler(scause: usize, sepc: usize, stval: usize) -> ! {
    print("TRAP scause = ");
    print(match scause {
        3 => "breakpoint",
        2 => "illegal instruction",
        13 => "load page fault",
        _ => "others",
    });
    print("\n");
    let _ = (sepc, stval);
    sbi_shutdown()
}


#[no_mangle]
pub extern "C" fn rust_main() -> ! {
    print("Hello from no_std\n");
    
    unsafe {
        asm!("csrw stvec, {0}", in(reg) trap_entry as *const () as usize);
        asm!("ebreak");
    }
    
    sbi_shutdown();
}