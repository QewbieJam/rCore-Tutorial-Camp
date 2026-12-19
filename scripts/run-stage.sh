#!/usr/bin/env bash
# 按阶段运行“从零实现最小内核”的证据程序（截图用）
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
stage="${1:-}"
case "$stage" in
  m1)
    echo "[m1] Day7/chain：Rust → ELF → QEMU/OpenSBI → SBI console 输出"
    cd "$ROOT/Day7/chain" && ./build.sh
    ;;
  m2)
    echo "[m2] Sv39 三级页表逐级走查"
    cd "$ROOT/Day8/sv39_pagetable" && cargo run
    ;;
  m3)
    echo "[m3] trap 三阶段处理（三轮 ecall）"
    cd "$ROOT/milestones/m3" && cargo run
    ;;
  m4)
    echo "[m4] 时间片轮转；进入后输入 t 三次，观察 0x1004/0x2004 交替，再输入 i 查看状态，q 退出"
    cd "$ROOT/Day9/kernel-lab" && cargo run
    ;;
  *)
    echo "usage: $0 m1|m2|m3|m4"; exit 1
    ;;
esac
