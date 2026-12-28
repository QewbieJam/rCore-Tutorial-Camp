#![no_std]
#![no_main]


mod sbi;
mod paging;
mod trap;
mod user;


use core::arch::{global_asm, asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;
use sbi::{fail, ok, print, sbi_putchar, sbi_shutdown, stage};
use paging::{enable_paging, PA_4K_PAGE, VA_4K_PAGE};


global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("trap.asm"));


const TOTAL: u32 = 6;
const VA_ALIAS_PAGE: usize = 0x4700_0000;
const PA_SCRATCH: usize = 0x8700_0000;
const SCRATCH_VALUE: u64 = 0xDEAD_BEEF_CAFE_BABE;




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

    print("\n");
    print("=== Self-OS ===\n");
    print("\n");

    stage(1, TOTAL, "内核启动");
    ok("SBI 串口输出");

    stage(2, TOTAL, "开启 Sv39 分页");
    enable_paging();
    ok("VA=PA 恒等映射 0x80000000..0xbfffffff");

    stage(3, TOTAL, "内核 trap（ebreak）");
    unsafe {
        asm!("csrw stvec, {0}", in(reg) trap_entry as *const () as usize);
        asm!("ebreak");
    }
    ok("scause=3 breakpoint 已返回");
    
    stage(4, TOTAL, "别名映射");
    unsafe {
        let via_va = VA_ALIAS_PAGE as *mut u64;
        let via_pa = PA_SCRATCH as *mut u64;
        *via_va = SCRATCH_VALUE;
        if *via_pa == SCRATCH_VALUE {
            ok("VA 0x47000000 -> PA 0x87000000");
        } else {
            fail("VA/PA 别名不一致");
        }
    }

    stage(5, TOTAL, "4K 页映射");
    unsafe {
        let via_va = VA_4K_PAGE as *mut u64;
        let via_pa = PA_4K_PAGE as *mut u64;
        *via_va = SCRATCH_VALUE;
        if *via_pa == SCRATCH_VALUE {
            ok("VA 0x00001000 -> PA 0x86000000");
        } else {
            fail("4K 映射不一致");
        }
    }

    stage(6, TOTAL, "进入用户态");
    user::load();
    todo!("sret → U");
    user::enter();




    sbi_shutdown();
}