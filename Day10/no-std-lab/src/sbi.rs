use core::arch::asm;

// 
pub fn sbi_putchar(c: u8) {
    unsafe {
        asm!("ecall", in("a7") 1usize, in("a0") c as usize, clobber_abi("C"));
    }
}

pub fn print(s: &str) {
    for b in s.bytes() {
        sbi_putchar(b);
    }
}

pub fn sbi_shutdown() -> ! {
    unsafe {
        asm!("ecall", in("a7") 8usize, options(noreturn));
    }
}