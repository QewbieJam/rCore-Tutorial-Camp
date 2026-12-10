
const CTX_U64: usize = 34;


#[repr(C)]
struct TrapContext {
    x: [u64; 32],       // 定义 32 个通用寄存器, 各 64 位
    sstatus: u64,       // 定义 Supervisor Status 寄存器, 64 位, CSR
    sepc:u64,           // 定义 Supervisor Exception Program Counter 寄存器, 64 位, CSR

}


struct Cpu {
    x: [u64; 32],
    sstatus: u64,
    sepc: u64,
    scause: u64,        // 定义 Supervisor Cause 寄存器, 64 位, CSR
    stval: u64,         // 定义 Supervisor Trap Value 寄存器, 64 位, CSR
    sscratch: u64,      // 定义 Supervisor Scratch 寄存器, 64 位, CSR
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


fn trap_entry(cpu: &mut Cpu, user_sp: u64) -> *mut TrapContext {
    // ① csrrw sp, sscratch sp
    let mut sp = cpu.sscratch;
    cpu.sscratch = user_sp;

    // ② addi sp, sp, -34*8
    sp -= ( CTX_U64 * 8 ) as u64;

    // ③ 34 条 sd
    let slot = sp as *mut TrapContext;
    unsafe { slot.write(cpu.save()) };
    slot
}


fn trap_handler(cpu: &mut Cpu, slot: *mut TrapContext) {        // 对于裸指针 slot，对它的操作都需要添加 unsafe
    let mut ctx = unsafe { slot.read() };
    println!("[ TRAP ] sepc = {:#x}, scause = {:#x}, stval = {:#x}", ctx.sepc, cpu.scause, cpu.stval);

    match cpu.scause {
        8 => {
            println!("PRINT: System Call, sepc += 4");
            ctx.sepc += 4;                  // sepc 永远指向那条“还没算完成”的指令
            unsafe { slot.write(ctx)};
        }
        12 | 13 | 15 => {
            println!("ERROR: Page Fault");
        }
        _ => {
            panic!("ERROR: Unsupported scause: {:#x}", cpu.scause);
        }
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
        sscratch: 0,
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

// M3-1

    // 4 KB 内核栈, 使用 u64 数组模拟
    let mut kstack = [0u64; 512];       // *** 由于是定长数组，保存在栈上

    // TrapContext 占用 34 个 u64, 存放栈顶
    let base = 512 - 34;
    
    kstack[base..base + 32].copy_from_slice(&ctx.x);
    kstack[base + 32] = ctx.sstatus;
    kstack[base + 33] = ctx.sepc;
    
    println!("PRINT: kstack[{}] = {} (a0)", base + 10, kstack[base + 10]);  // 之前修改的 x[10], 也就是 a0 寄存器
    println!("PRINT: kstack[{}] = {:#x} (sepc)", base + 33, kstack[base + 33]);

// M3-2
// csrrw sp, sscratch, sp

    let kstack_base = kstack.as_ptr() as u64;
    cpu.sscratch = kstack_base + 4096;          // 获取这块内存的最高边界，作为初始的 sp
    println!("PRINT: Initialization, cpu.sscratch = {:#x}", cpu.sscratch);

    let user_sp = 0x1000_0000u64;           // 用户态 sp


// M3-3

    let ctx_slot = trap_entry(&mut cpu, user_sp);
    println!("PRINT: TrapContext @ {:#x}", ctx_slot as u64);


    cpu.scause = 8;         // 来自 U Mode 的 ecall
    trap_handler(&mut cpu, ctx_slot);


    let back = unsafe { ctx_slot.read() };
    println!("PRINT: 读回 —— sepc = {:#x}", back.sepc);

}