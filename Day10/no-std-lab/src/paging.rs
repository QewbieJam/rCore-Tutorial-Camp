use core::arch::asm;

// ---- PTE 标志位 ----
pub const PTE_V: u64 = 1 << 0;
pub const PTE_R: u64 = 1 << 1;
pub const PTE_W: u64 = 1 << 2;
pub const PTE_X: u64 = 1 << 3;
pub const PTE_U: u64 = 1 << 4;

pub const PTE_POINTER: u64 = PTE_V;
pub const PTE_KERNEL: u64 = PTE_V | PTE_R | PTE_W | PTE_X;
pub const PTE_USER_CODE: u64 = PTE_V | PTE_R | PTE_W | PTE_X | PTE_U;
pub const PTE_USER_STACK: u64 = PTE_V | PTE_R | PTE_W | PTE_U;

// ---- 物理内存 ----
pub const PA_4K_PAGE: usize = 0x8600_0000;
pub const PA_USER_CODE: usize = 0x8400_0000;
pub const PA_USER_STACK: usize = 0x8500_0000;
pub const PA_SCRATCH: usize = 0x8700_0000;

// ---- 虚拟地址布局 ----
pub const VA_4K_PAGE: usize = 0x0000_1000;
pub const VA_USER_CODE: usize = 0x0001_0000;
pub const VA_USER_STACK: usize = 0x0002_0000;
pub const VA_ALIAS_PAGE: usize = 0x4700_0000;
pub const USER_STACK_TOP: usize = VA_USER_STACK + 0x1000;

#[repr(C, align(4096))]
struct Table([u64; 512]);

static mut ROOT: Table = Table([0; 512]);
static mut L1: Table = Table([0; 512]);
static mut L0: Table = Table([0; 512]);

fn pte(pa: usize, flags: u64) -> u64 {
    ((pa >> 12) as u64) << 10 | flags
}

fn map_gigapage(root: *mut u64, vpn2: usize, pa: usize, flags: u64) {
    unsafe { *root.add(vpn2) = pte(pa, flags); }
}

fn map_4k(l0: *mut u64, vpn0: usize, pa: usize, flags: u64) {
    unsafe { *l0.add(vpn0) = pte(pa, flags); }
}

/// 打开 Sv39 分页：内核恒等映射 + 别名 + 三层 4K 页 + 用户页
pub fn enable() {
    let root = core::ptr::addr_of_mut!(ROOT) as *mut u64;
    let l1 = core::ptr::addr_of_mut!(L1) as *mut u64;
    let l0 = core::ptr::addr_of_mut!(L0) as *mut u64;

    // 1) 先映射内核自己（VA 0x8000_0000 -> PA 0x8000_0000，1 GiB）
    map_gigapage(root, 2, 0x8000_0000, PTE_KERNEL);

    // 2) 写 satp 开分页
    let satp = (8u64 << 60) | ((root as usize >> 12) as u64);
    unsafe {
        asm!("csrw satp, {0}", in(reg) satp);
        asm!("sfence.vma");
    }

    // 3) 别名：VA 0x4000_0000 段 -> 同一个物理内存
    map_gigapage(root, 1, 0x8000_0000, PTE_KERNEL);

    // 4) 三层 4K 页：root[0] -> L1[0] -> L0[...]
    unsafe {
        *root.add(0) = pte(l1 as usize, PTE_POINTER);
        *l1.add(0) = pte(l0 as usize, PTE_POINTER);
    }
    map_4k(l0, 1, PA_4K_PAGE, PTE_KERNEL);
    map_4k(l0, 16, PA_USER_CODE, PTE_USER_CODE);
    map_4k(l0, 32, PA_USER_STACK, PTE_USER_STACK);

    unsafe { asm!("sfence.vma"); }
}
