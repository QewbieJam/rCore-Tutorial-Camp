#![no_std]
#![no_main]


mod sbi;
mod paging;
mod trap;


use core::arch::{global_asm, asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;
use sbi::{print, sbi_shutdown};
use paging::enable_paging;
use crate::sbi::sbi_putchar;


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


#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(Console, "[PANIC] {}", info);
    sbi_shutdown();
}



#[no_mangle]
pub extern "C" fn rust_main() -> ! {
    print("[PRINT] Hello from no_std\n");
    enable_paging();
    print("[PRINT] Sv39 Paging \x1b[32mON\x1b[0m\n");
    
    unsafe {
        asm!("csrw stvec, {0}", in(reg) trap_entry as *const () as usize);
        asm!("ebreak");
    }
    
    unsafe {
        let via_va = 0x4700_0000 as *mut u64;
        let via_pa = 0x8700_0000 as *mut u64;
        *via_va = 0xDEAD_BEEF_CAFE_BABE;
        if *via_pa == 0xDEAD_BEEF_CAFE_BABE {
            print("[PRINT] VA -> PA alias \x1b[32mOK\x1b[0m\n");
        } else {
            print("[PRINT] VA -> PA alias \x1b[31mFailed\x1b[0m\n");
        }
    }



    print("[INFO] Back from Trap\n");
    sbi_shutdown();
}