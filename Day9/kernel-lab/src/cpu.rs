// 硬件模型：CSR + 通用寄存器
pub const CTX_U64: usize = 34;

#[repr(C)]
pub struct TrapContext {
    pub x: [u64; 32], // 32 个通用寄存器，256 字节
    pub sstatus: u64, // Supervisor Status，8 字节
    pub sepc: u64,    // Supervisor Exception Program Counter，8 字节
}

pub struct Cpu {
    pub x: [u64; 32],
    pub sstatus: u64,
    pub sepc: u64,
    pub scause: u64,   // Supervisor Cause
    pub stval: u64,    // Supervisor Trap Value
    pub sscratch: u64, // Supervisor Scratch
}

impl Cpu {
    pub fn save(&self) -> TrapContext {
        TrapContext {
            x: self.x,
            sstatus: self.sstatus,
            sepc: self.sepc,
        }
    }

    pub fn restore(&mut self, ctx: &TrapContext) {
        self.x = ctx.x;
        self.sstatus = ctx.sstatus;
        self.sepc = ctx.sepc;
    }
}
