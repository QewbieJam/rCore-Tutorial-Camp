use core::arch::asm;


#[repr(C, align(4096))]
struct RootTable([u64; 512]);

static mut ROOT: RootTable = RootTable([0; 512]);
static mut L1: RootTable = RootTable([0; 512]);
static mut L0: RootTable = RootTable([0; 512]);

// ADD CAUTION
pub fn enable_paging() {
    let root = core::ptr::addr_of_mut!(ROOT) as *mut u64;
    unsafe {
        // vpn2
   
        *root.add(2) = (0x80000u64 << 10) | 0b1111;
        // satp 前 8 位 1000, Sv39
        let satp = (8u64 << 60) | ((root as usize >> 12) as u64);
        asm!("csrw satp, {0}", in(reg) satp);
        asm!("sfence.vma");
    }

    unsafe {
        // 非恒等映射
        *root.add(1) = (0x80000u64 << 10) | 0b1111;
        asm!("sfence.vma");
    }

}