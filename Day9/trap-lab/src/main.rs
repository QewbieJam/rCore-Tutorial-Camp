const INTERRUPT_FLAG: u64 = 1 << 63;


#[derive(Debug)]
enum StvalKind {
    Addr,       // 出错地址   
    Insn,       // 指令编码
    Va,         // 虚拟地址错误
    Zero,       // 
    None,       // 不适用
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Class {
    Exception,
    Interrupt,
}


struct Trap {
    raw: u64,
}

impl Trap {
    
    // Trap 的三个基本方法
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

    // stval 的内容，由 scause 决定
    fn stval_kind(&self) -> StvalKind {
        match (self.class(), self.code()) {
            (Class::Exception, 0) | (Class::Exception, 1) | (Class::Exception, 3) |
            (Class::Exception, 4) | (Class::Exception, 5) | (Class::Exception, 6) |
            (Class::Exception, 7) => StvalKind::Addr,

            (Class::Exception, 2) => StvalKind::Insn,

            (Class::Exception, 8) | (Class::Exception, 9) | (Class::Exception, 11) => StvalKind::Zero,
            
            (Class::Exception, 12) | (Class::Exception, 13) | (Class::Exception, 15) => StvalKind::Va,

            (Class::Exception, 20) | (Class::Exception, 21) | (Class::Exception, 22) | (Class::Exception, 23) |
            (Class::Interrupt, 0) | (Class::Interrupt, 1) | (Class::Interrupt, 3) |
            (Class::Interrupt, 4) | (Class::Interrupt, 5) | (Class::Interrupt, 7) |
            (Class::Interrupt, 8) | (Class::Interrupt, 9) | (Class::Interrupt, 11) |
            (Class::Interrupt, 13)  => StvalKind::None, // 中断 不带 stval 信息
            _ => StvalKind::None,       // 其它 不带 stval 信息
        }
    }
}


fn route(t: &Trap, medeleg: u64, mideleg: u64) -> &'static str {
    let code = t.code();
    if code >= 64 {
        return "M(越界)";
    }
    let bit = 1u64 << code;
    let ok = match t.class() {
        Class::Exception => medeleg & bit != 0,
        Class::Interrupt => mideleg & bit != 0,
    };
    if ok { " S " } else { " M " }
}


fn describe(t: &Trap, stval: u64) -> String {
    match t.stval_kind() {
        StvalKind::Va => format!("va = {:#x}", stval),
        StvalKind::Addr => format!("addr = {:#x}", stval),
        StvalKind::Insn => format!("insn = {:#x}", stval),
        StvalKind::Zero => "0 (不支持)".to_string(),
        StvalKind::None => "-".to_string(),
    }
}



fn main() {
    // let raw = 0x8000_0000_0000_000Du64;
    // let t = Trap { raw };
    // println!("Raw Class: {:?}", t.class());
    // println!("Raw Code: {}", t.code());
    // println!("Raw Name: {}", t.name());

    // 假设有一组异常值
    let medeleg: u64 = 0xffff_ffff;             // 二进制 32 个 1
    let mideleg: u64 = (1 << 1) | (1 << 5) | (1 << 9);      // 0x222 = 546

    println!("medeleg = {:#x}, mideeleg = {:#x}", medeleg, mideleg);

    let samples: [(u64, u64); 6] = [
        (0x8, 0),
        (0x2, 0x13),
        (0xf, 0x1000),
        (0x8000_0000_0000_0005, 0),
        (0x8000_0000_0000_0009, 0),
        (0x8000_0000_0000_0001, 0),
    ];

    for (raw, stval) in samples {
        let t = Trap { raw };
        println!(
            "{:#018x}   {:<10}  {:<2}   {:<30}  {:<16}  -> {}",
            raw,
            format!("{:?}", t.class()),
            t.code(),
            t.name(),
            describe(&t, stval),
            route(&t, medeleg, mideleg),
        );
    }
}
