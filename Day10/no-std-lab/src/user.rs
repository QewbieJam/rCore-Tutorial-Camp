
use core::arch::asm;
use crate::paging::{PA_USER_CODE, VA_USER_CODE, VA_USER_STACK};

pub const USER_STACK_TOP: usize = VA_USER_STACK + 0x1000;

const SPP_BIT: usize = 1 << 8;      // sstatus.SPP
const SPP_BIT: usize = 1 << 8;      // sstatus.SPP
