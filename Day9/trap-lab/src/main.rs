const INTERRUPT_FLAG: u64 = 1 << 63;


#[derive(Debug, Clone, Copy, PartialEq)]
enum Class {
    Exception,
    Interrupt,
}

struct Trap {
    raw: u64,
}

impl Trap {
    fn class(&self) -> Class {
        if self.raw & INTERRUPT_FLAG != 0 {
            Class::Interrupt            // 63位(从零开始) -> 1
        } else {
            Class::Exception            // 63位 -> 0
        }
    }
    fn code(&self) -> u64 {
        self.raw & !INTERRUPT_FLAG
    }

    fn name(&self) -> &'static str {
        match(self.class(), self.code()) {
            (Class::Exception, 0) => "Instruction address misaligned",
            (Class::Exception, 1) => "Instruction access fault",
            (Class::Exception, 2) => "Illegal instruction",         // 非法指令, rCore / mini-pcb
            (Class::Exception, 3) => "Breakpoint",                  // 断点, rCore / mini-pcb
            (Class::Exception, 4) => "Load address misaligned",
            (Class::Exception, 5) => "Load access fault",
            (Class::Exception, 6) => "Store/AMO address misaligned",
            (Class::Exception, 7) => "Store/AMO access fault",
            (Class::Exception, 8) => "Environment call from U-mode",    // 用户态系统调用, rCore / mini-pcb
            (Class::Exception, 9) => "Environment call from S-mode",
            (Class::Exception, 11) => "Environment call from M-mode",
            (Class::Exception, 12) => "Instruction page fault",         // 取指缺页, rCore / mini-pcb
            (Class::Exception, 13) => "Load page fault",                // 读缺页, rCore / mini-pcb
            (Class::Exception, 15) => "Store/AMO page fault",           // 写缺页, rCore / mini-pcb
            (Class::Exception, 20) => "Instruction guest-page fault",
            (Class::Exception, 21) => "Load guest-page fault",
            (Class::Exception, 22) => "Virtual instruction",
            (Class::Exception, 23) => "Store/AMO guest-page fault",

            (Class::Interrupt, 0) => "User software interrupt",
            (Class::Interrupt, 1) => "Supervisor software interrupt",
            (Class::Interrupt, 3) => "Machine software interrupt",
            (Class::Interrupt, 4) => "User timer interrupt",
            (Class::Interrupt, 5) => "Supervisor timer interrupt",
            (Class::Interrupt, 7) => "Machine timer interrupt",
            (Class::Interrupt, 8) => "User external interrupt",
            (Class::Interrupt, 9) => "Supervisor external interrupt",
            (Class::Interrupt, 11) => "Machine external interrupt",
            (Class::Interrupt, 13) => "Counter overflow",

            _ => "unknown / reserved",
        }
    }
}


fn main() {
    let raw = 0x8000_0000_0000_000Du64;
    let t = Trap { raw };
    println!("Raw Class: {:?}", t.class());
    println!("Raw Code: {}", t.code());
    println!("Raw Name: {}", t.name());
}
