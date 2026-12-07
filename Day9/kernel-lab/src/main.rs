
#[repr(C)]
struct TrapContext {
    x: [u64; 32],       // 定义 32 个通用寄存器, 各 64 位
    sstatus: u64,       // 定义 Supervisor Status 寄存器, 64 位, CSR
    sepc:u64,           // 定义 Supervisor Exception Program Counter 寄存器, 64 位, CSR
    scause: u64,        // 定义 Supervisor Cause 寄存器, 64 位, CSR
    stval: u64,         // 定义 Supervisor Trap Value 寄存器, 64 位, CSR
}


struct Cpu {
    x: [u64; 32],
    sstatus: u64,
    sepc: u64,
    scause: u64,
    stval: u64,
}

impl Cpu {
    fn save(&self) -> TrapContext {
        TrapContext {
            x: self.x,
            sstatus: self.sstatus,
            sepc: self.sepc,
            scause: self.scause,
            stval: self.stval,
        }
    }
    fn restore(&mut self, ctx: &TrapContext) {
        self.x = ctx.x;
        self.sstatus = ctx.sstatus;
        self.sepc = ctx.sepc;
        self.scause = ctx.scause;
        self.stval = ctx.stval;
    }
}


fn main() {
    println!("PRINT: size of TrapContext = {} Bytes", std::mem::size_of::<TrapContext>());

    let mut cpu = Cpu {
        x: [0; 32],
        sstatus: 0x2,           // SIE
        sepc: 0x1004,           // 假设的随机值
        scause: 0,
        stval: 0,
    };
    cpu.x[10] = 42;             // x10(a0) = 42, 也可以写作 0x42 或 0b00101010

    println!("PRINT: CPU a0: {}, sstatus: {:#x}, sepc: {:#x} ", cpu.x[10], cpu.sstatus, cpu.sepc);


    let mut ctx = cpu.save();
    println!("PRINT: ctx.sepc = {:#x}, ctx.x[10] = {}", ctx.sepc, ctx.x[10]);

    println!("PRINT: Do a little test.");
    // 做一个小修改
    ctx.x[10] = 10000;
    cpu.restore(&ctx);
    println!("PRINT: After restored, cpu.x[10] = {:#x}", cpu.x[10]);

}