#![no_std]
#![no_main]


use core::arch::{global_asm, asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;


global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("trap.asm"));


#[repr(C, align(4096))]
struct RootTable([u64; 512]);

static mut ROOT: RootTable = RootTable([0; 512]);

// ADD CAUTION
fn enable_paging() {
    let root = core::ptr::addr_of_mut!(ROOT) as *mut u64;
    unsafe {
        // vpn2
   
        *root.add(2) = (0x80000u64 << 10) | 0b1111;
        // satp 前 8 位 1000, Sv39
        let satp = (8u64 << 60) | ((root as usize >> 12) as u64);
        asm!("csrw satp, {0}", in(reg) satp);
        asm!("sfence.vma");
    }

    unsafe {
        // 非恒等映射
        *root.add(1) = (0x80000u64 << 10) | 0b1111;
        asm!("sfence.vma");
    }

}


struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            sbi_putchar(b);
        }
        Ok(())
    }
}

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