use core::arch::asm;


pub const GREEN: &str = "\x1b[32m";
pub const RED: &str = "\x1b[31m";
pub const YELLOW: &str = "\x1b[33m";
pub const RESET: &str = "\x1b[0m";



pub fn print_num(mut n: usize) {
    if n == 0 {
        sbi_putchar(b'0');
        return;
    }
    let mut buf = [0u8; 20];
    let mut i = 0;
    while n > 0 {
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        i += 1;
    }
    while i > 0 {
        i -= 1;
        sbi_putchar(buf[i]);
    }
}


pub fn print_hex(n: usize) {
    const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";
    print("0x");
    let mut started = false;
    for shift in (0..usize::BITS).step_by(4).rev() {
        let c = HEX_DIGITS[((n >> shift) & 0xF) as usize];
        if c != b'0' || started || shift == 0 {
            started = true;
            sbi_putchar(c);
        }
    }
}

/// 打印 "[n/total] 名字"
pub fn stage(n: u32, total: u32, name: &str) {
    print("[");
    print_num(n as usize);
    print("/");
    print_num(total as usize);
    print("] ");
    print(name);
}

fn tag(text: &str, color: &str, detail: &str) {
    print("  ");
    print(color);
    print(text);
    print(RESET);
    if !detail.is_empty() {
        print("  ");
        print(detail);
    }
    print("\n");
}

pub fn ok(detail: &str) { tag("OK", GREEN, detail); }
pub fn fail(detail: &str) { tag("FAILED", RED, detail); }
pub fn todo(detail: &str) { tag("...", YELLOW, detail); }


 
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