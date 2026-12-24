#![no_std]
#![no_main]

mod paging;
mod sbi;
mod trap;
mod user;

use core::arch::{asm, global_asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;

use paging::{PA_4K_PAGE, PA_SCRATCH, VA_4K_PAGE, VA_ALIAS_PAGE};
use sbi::{fail, ok, print, putchar, shutdown, stage, todo};

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("trap.asm"));

struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            putchar(b);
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
    shutdown();
}

const TOTAL: u32 = 6;
const SCRATCH_VALUE: u64 = 0xDEAD_BEEF_CAFE_BABE;

fn check_alias() -> bool {
    unsafe {
        core::ptr::write_volatile(VA_ALIAS_PAGE as *mut u64, SCRATCH_VALUE);
        core::ptr::read_volatile(PA_SCRATCH as *const u64) == SCRATCH_VALUE
    }
}

fn check_4k_page() -> bool {
    unsafe {
        core::ptr::write_volatile(VA_4K_PAGE as *mut u64, SCRATCH_VALUE);
        core::ptr::read_volatile(PA_4K_PAGE as *const u64) == SCRATCH_VALUE
    }
}

#[no_mangle]
pub extern "C" fn rust_main() -> ! {
    print("=== Self-OS ===\n");

    stage(1, TOTAL, "内核启动");
    ok("SBI 串口输出");

    stage(2, TOTAL, "开启 Sv39 分页");
    paging::enable();
    ok("VA=PA 恒等映射 0x80000000..0xbfffffff");

    stage(3, TOTAL, "别名映射");
    if check_alias() { ok("VA 0x47000000 -> PA 0x87000000"); }
    else { fail("VA/PA 别名不一致"); }

    stage(4, TOTAL, "4K 页映射");
    if check_4k_page() { ok("VA 0x00001000 -> PA 0x86000000"); }
    else { fail("4K 页映射不一致"); }

    stage(5, TOTAL, "内核 trap（ebreak）");
    unsafe {
        asm!("csrw stvec, {0}", in(reg) trap_entry as *const () as usize);
        asm!("ebreak");
    }
    ok("scause=3 breakpoint 已返回");

    stage(6, TOTAL, "进入用户态");
    user::load();
    todo("sret -> U: sepc=0x00010000, sp=0x00021000");
    user::enter();
}
