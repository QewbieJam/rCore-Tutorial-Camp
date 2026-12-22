.section .text
.global trap_entry
.balign 4

trap_entry:
    addi sp, sp, -34*8
    sd x1,  1*8(sp)
    sd x3,  3*8(sp)
    sd x4,  4*8(sp)
    sd x5,  5*8(sp)
    sd x6,  6*8(sp)
    sd x7,  7*8(sp)
    sd x8,  8*8(sp)
    sd x9,  9*8(sp)
    sd x10, 10*8(sp)
    sd x11, 11*8(sp)
    sd x12, 12*8(sp)
    sd x13, 13*8(sp)
    sd x14, 14*8(sp)
    sd x15, 15*8(sp)
    sd x16, 16*8(sp)
    sd x17, 17*8(sp)
    sd x18, 18*8(sp)
    sd x19, 19*8(sp)
    sd x20, 20*8(sp)
    sd x21, 21*8(sp)
    sd x22, 22*8(sp)
    sd x23, 23*8(sp)
    sd x24, 24*8(sp)
    sd x25, 25*8(sp)
    sd x26, 26*8(sp)
    sd x27, 27*8(sp)
    sd x28, 28*8(sp)
    sd x29, 29*8(sp)
    sd x30, 30*8(sp)
    sd x31, 31*8(sp)

    // 保存 trap 前的 sp (x2) : sp 已减 272
    addi t0, sp, 34*8
    sd t0, 2*8(sp)

    csrr t0, sstatus
    sd t0, 32*8(sp)
    csrr t0, sepc
    sd t0, 33*8(sp)

    mv a0, sp
    call trap_handler

    ld t0, 33*8(sp)
    csrw sepc, t0       // 读出 sepc, 存入 CSR
    ld t0, 32*8(sp)
    csrw sstatus, t0    // 读出 sstatus, 存入 CSR

// sstatus 中包含 SPP（sret 返回后进入哪个特权级）、SPIE（返回后是否恢复中断）和 SIE
// sret 会按这些位恢复特权级和中断使能，因此这些位必须写回。


    ld x31, 31*8(sp)
    ld x30, 30*8(sp)
    ld x29, 29*8(sp)
    ld x28, 28*8(sp)
    ld x27, 27*8(sp)
    ld x26, 26*8(sp)
    ld x25, 25*8(sp)
    ld x24, 24*8(sp)
    ld x23, 23*8(sp)
    ld x22, 22*8(sp)
    ld x21, 21*8(sp)
    ld x20, 20*8(sp)
    ld x19, 19*8(sp)
    ld x18, 18*8(sp)
    ld x17, 17*8(sp)
    ld x16, 16*8(sp)
    ld x15, 15*8(sp)
    ld x14, 14*8(sp)
    ld x13, 13*8(sp)
    ld x12, 12*8(sp)
    ld x11, 11*8(sp)
    ld x10, 10*8(sp)
    ld x9,  9*8(sp)
    ld x8,  8*8(sp)
    ld x7,  7*8(sp)
    ld x6,  6*8(sp)
    ld x5,  5*8(sp)
    ld x4,  4*8(sp)
    ld x3,  3*8(sp)
    // 无 x2, sp
    ld x1,  1*8(sp)
    // 无 x0， 0


    addi sp, sp, 34*8
    sret
