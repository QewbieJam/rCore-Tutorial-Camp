
const V: usize = 0b0001;
const R: usize = 0b0010;
const W: usize = 0b0100;

#[allow(dead_code)]
const X: usize = 0b1000;
#[allow(dead_code)]
const U: usize = 0b1_0000;


#[derive(Clone, Copy)]
enum Access {
    Fetch,
    Load,
    Store,
}

impl Access {
    fn scause(&self) -> u64 {
        match self {
            Access::Fetch => 12,
            Access::Load => 13,
            Access::Store => 15,
        }
    }
}


struct Fault {
    scause: u64,
    stval: usize,
}

struct Trap {
    scause: u64,
    stval: usize,
    sepc: usize,
}




// ==============
// 1. 模拟物理内存
// ==============
struct PhysMem {
    base: usize,            // 物理内存起始地址
    data: Vec<u8>,          // 实际存储的字节数组（缓冲区）
}
impl PhysMem {
    pub fn new(base: usize, size_mb: usize) -> Self {       // 初始化函数
        let byte_size = size_mb * 1024 * 1024;        // 将 B 转换成 MB
        Self {
            base,
            data: vec![0; byte_size],
        }               // 初始化全零缓冲区，返回结构体
    }

    pub fn read_u64(&self, addr: usize) -> Option<u64> {
        //  边界检查
        if addr < self.base || addr + 8 > self.base + self.data.len() {  // 判断是否会溢出（？）
            return None;
        }

        let offset = addr - self.base; // 把 物理地址 转换成 Vec 下标
        // 取 8 字节，按小端拼成 u64
        Some(u64::from_le_bytes(self.data[offset..offset + 8].try_into().unwrap()))
        // 1. 切 8 字节
        // 2. 变成 [u8; 8]
        // 3. 拼成 u64
        // 4. 包装返回
    }

    pub fn write_u64(&mut self, addr:usize, val: u64) {
        let offset = addr - self.base;
        self.data[offset..offset + 8].copy_from_slice(&val.to_le_bytes())
    }
}

// ==============
// 2. 物理页分配器（Frame Allocator）【3.0新增】
// ==============

struct FrameAlloc {
    next: usize,
}

impl FrameAlloc {
    // 初始化分配器，指定起始物理地址
    pub fn new(start_addr: usize) -> Self {
        Self { next: start_addr }
    }

    // 分配一个物理页（4KB），返回其物理地址
    pub fn alloc_page(&mut self) -> usize {
        let addr = self.next;
        self.next += 0x1000;        // 指针后移 4KB
        addr
    }

}

// ==============
// 3. 页表管理器（Sv39 三级）
// ==============

struct PageTable {
    phys_mem: PhysMem,
    root_ppn: usize,    // 根页表（L2）的物理页号 PPN
}

impl PageTable {
    pub fn new(phys_mem: PhysMem, root_ppn: usize) -> Self {
        Self { phys_mem, root_ppn }
    }

    // 【核心】map 函数：在指定页表的指定索引处写入一个 PTE
    // table_ppn: 当前页表的物理页号 (PPN)
    // idx:       页表中的索引 (0-511)
    // next_ppn:  下一级页表或最终数据页的物理页号
    // flags:     权限标志位 (如 0b001, 0b1011 等)
    fn map(&mut self, table_ppn: usize, idx: usize, next_ppn: usize, flags: usize) {
        // 1. 计算 PTE 在物理内存中的真实地址
        let pte_addr = (table_ppn << 12) + (idx << 3);
        // 2. 构造 PTE：PPN 左移 10 位，然后与 flags 按位或
        let pte = ((next_ppn << 10) | flags) as u64;
        // 3. 写入物理内存
        self.phys_mem.write_u64(pte_addr, pte);
        // 打印调试信息
        println!("[MAP] table_ppn={:#x} idx={} -> pte_addr={:#x}, pte={:#x}", table_ppn, idx, pte_addr, pte);
    }

    // 辅助方法 read_pte()
    // 给定一个页表的 PPN 和 idx，读取其中的 PTE
    fn read_pte(&self, ppn:usize, idx: usize) -> Option<(usize, usize)> {
        // 计算该 PTE 在物理内存中的真实地址
        let pte_addr = (ppn << 12) + (idx  << 3);
        // 从物理内存读取，如果越界则返回 None
        let pte = self.phys_mem.read_u64(pte_addr)? as usize;
        // 检查 Valid 位（最低位是否为 1）
        if pte & 1 == 0 { return None; }
        Some((pte_addr, pte))
    }


    // 【核心】Sv39 三级地址翻译: 失败时返回 trap 现场 —— 12.2
    fn translate(&self, va: usize， access: Access) -> Result<usize, Fault> {


        let mut ppn = self.root_ppn;
        let levels = ["L2", "L1", "L0"];

        for(level_idx, level_name) in levels.iter().enumerate() {
            let vpn = (va >> (12 + (2 - level_idx) * 9)) & 0x1FF;

            // 调用辅助函数，解构 addr 和 pte
            let (pte_addr, pte) = self.read_pte(ppn, vpn) {
                let vpn = (va >> (12 + (2 - level_idx) * 9)) & 0x1FF;

                let (pte_addr, pte) = match self.read_pte(ppn, vpn) {
                    Some(x) => x,
                    None => {
                        println!("[{}] ppn={:#x} idx={} -> V=0, 翻译失败", level_name, ppn, vpn);
                        return Err(Fault {
                            scause: access.scause(), 
                            stval: va,
                        });
                    }
                }
            }

            let is_leaf = (pte & 0b1110) != 0;
            let next_ppn = pte >> 10;
            // let flags = pte & 0x3FF;

            if is_leaf {

                let offset = va & 0xFFF;
                let pa = (next_ppn << 12) | offset;
                println!("[{}] ppn={:#x} idx={} addr={:#x} pte={:#x} -> LEAF, PA={:#x}",
                         level_name, ppn, vpn, pte_addr, pte, pa);
                         
                return Ok(pa);
            }
            println!("[{}] ppn={:#x} idx={} addr={:#x} pte={:#x} -> next ppn {:#x}",
                         level_name, ppn, vpn, pte_addr, pte, next_ppn);
                         
            ppn = next_ppn;
        }
        Err(Fault {
            scause: access.scause(),
            stval: va,
        })
    }
}


fn demand_page(pt: &mut PageTable, alloc: &mut FrameAlloc, l0_ppn: usize, va: usize) {
    let vpn0 = (va >> 12) & 0x1FF;
    let frame = alloc.alloc_page();
    println!(" [alloc] 分配物理页 {:#x} ", frame);
    pt.map(l0_ppn, vpn0, framee >> 12, V | R | W);      // 
    println!(" [sfence.vma] 冲刷 TLB (模拟) ");
}

fn trap_handler(trap: &mut Trap, pt: &mut PageTable, alloc: &mut FrameAlloc, l0_ppn: usize) {
    println!(" [trap] scause={:#x} stval={:#x} sepc={:#x} ", trap.scause, trap.stval, trap.sepc);
    match trap.scause {
        12 | 13 | 15 => {
            demand_page(pt, alloc, l0_ppn, trap.stval);
            println!(" -> sepc 保持 {:#x} ", trap.sepc);
        }
        8 => {
            println!(" -> 系统调用, sepc += 4 ");
            trap.sepc += 4;
        }
        _ => {
            println!(" -> 位置 scause "),
        }
    }
}



fn main() {

    let mut frame_alloc = FrameAlloc::new(0x8060_0000);

    let root_ppn = frame_alloc.alloc_page() >> 12;
    let l1_ppn = frame_alloc.alloc_page() >> 12;
    let l0_ppn = frame_alloc.alloc_page() >> 12;
    println!("root={:#x} l1={:#x} l0={:#x}\n", root_ppn, l1_ppn, l0_ppn);

    let mut pt = PageTable::new(PhysMem::new(0x8020_0000, 8), root_ppn);

    // 三级链路 L2， L1， L0
    pt.map(root_ppn, 0, l1_ppn, V);
    pt.map(l1_ppn, 0, l0_ppn, V);

    // 只映射 0x1000 (vpn0 = 1)
    let f = frame_alloc.alloc_page();           // 从分配器要一页: 返回物理地址 0x80603000
    pt.map(l0_ppn, 1, f >> 12, V | R | W);      // 把页号写进 L0 页表第 1 项

    println!("\n--- 1. 访问已映射的 0x1000 ---\n");
    println!("{:x?}\n", pt.translate(0x1000, Access::Load).map_err(|e| (e.scause, e.stval)));

    println!("\n--- 2. 访问未映射的 0x2000 ---\n");
    match pt.translate(0x2000, Access::Load) {
        Ok(pa) => {
            println!("{:#x}", pa)
        }
        Err(e) => {
            let mut t = Trap {
                scause: e.scause,
                stval: e.stval,
                sepc: e.sepc,
            };
            println!("--- trap handler ---");
            trap_handler(&mut t, &mut pt, &mut frame_alloc, l0_ppn);
            println!("--- after sret then retry ---");
            println!("{:x?}", pt.translate(0x2000, Access::Load).map_err(|e| (e.scause, e.stval)));
        }
    }

    println!("\n--- 3. 同一个未映射地址，谁访问决定 scause ---\n");
    for(name, acc) in [("取指", Access::Load), ("读", Access::Load), ("写", Access::Store)] {
        if let Err(e) = pt.trranslatee(0x3000, acc) {
            println!("{name}: scause={} stval={:#x}", e.scause, e.stval);
        }
    }

    println!("\n--- 4. syscall 推进 sepc ---\n");
    let mut t = Trap {
        scause: 8,
        stval: 0,
        sepc: 0x20a0,
    };
    trap_handler(&mut t, &mut pt, &mut frame_alloc, l0_ppn);
    println!("sret 后的 pc: {:#x}", t.sepc);
}
