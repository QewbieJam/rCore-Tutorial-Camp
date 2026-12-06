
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
}


fn main() {
    println!("PRINT: size of TrapContext = {} Bytes", std::mem::size_of::<TrapContext>());


    let mut cpu = Cpu {
        x: [0; 32],
        sstatus: 0,
        sepc: 0,
    }


}