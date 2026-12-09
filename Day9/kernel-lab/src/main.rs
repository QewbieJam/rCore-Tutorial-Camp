
#[repr(C)]
struct TrapContext {
    x: [u64; 32],       // 定义 32 个通用寄存器, 各 64 位
    sstatus: u64,       // 定义 Supervisor Status 寄存器, 64 位, CSR
    sepc:u64,           // 定义 Supervisor Exception Program Counter 寄存器, 64 位, CSR
    // scause: u64,        // 定义 Supervisor Cause 寄存器, 64 位, CSR
    // stval: u64,         // 定义 Supervisor Trap Value 寄存器, 64 位, CSR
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
        }
    }
    fn restore(&mut self, ctx: &TrapContext) {
        self.x = ctx.x;
        self.sstatus = ctx.sstatus;
        self.sepc = ctx.sepc;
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

    // 4 KB 内核栈, 使用 u64 数组模拟
    let mut kstack = [0u64; 512];

    // TrapContext 占用 34 个 u64, 存放栈顶
    let base = 512 - 34;
    
    kstack[base..base + 32].copy_from_slice(&ctx.x);
    kstack[base + 32] = ctx.sstatus;
    kstack[base + 33] = ctx.sepc;
    
    println!("PRINT: kstack[{}] = {} (a0)", base + 10, kstack[base + 10]);  // 之前修改的 x[10], 也就是 a0 寄存器
    println!("PRINT: kstack[{}] = {:#x} (sepc)", base + 33, kstack[base + 33]);


}