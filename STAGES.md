# 四阶段证据截图（run-stage.sh）

每个阶段用一条命令跑出来，输出即截图内容。

| 阶段 | 目录 | 命令 | 关键输出 | 对应图 |
|---|---|---|---|---|
| M1 启动与串口 | `Day7/chain` | `./build.sh`（QEMU + OpenSBI） | OpenSBI banner + `Domain0 Next Address: 0x80200000` + SBI console 打印 `6` | 图 1 |
| M2 Sv39 分页 | `Day8/sv39_pagetable` | `cargo run` | `[L2]/[L1]/[L0]` 逐级走查，`[VA]: 80200000`、`[PA]: 80200000` | 图 2 |
| M3 陷入处理 | `milestones/m3` | `cargo run` | 三轮 ecall：`sepc = 0x1004 → 0x1008 → 0x100c`（next pc 到 `0x1010`） | 图 3 |
| M4 任务与调度 | `Day9/kernel-lab` | `cargo run`（交互输入 `t` `t` `t` `i`，`q` 退出） | `[timer] 1/3、2/3 tick(s) keep going`，`3 ticks used up, switching`，`Current PID: 1 → 2`，`sepc 0x1004/0x2004` | 图 4 |
| M5 裸机 no_std | `Day10/no-std-lab` | `cargo run --release`（QEMU + OpenSBI） | OpenSBI banner + `Hello from no_std`，随后 QEMU 自行退出 | 图 5 |

## 用法

```bash
cd ~/rCore-Tutorial-Camp
cd jupiter-mk && make run STAGE=m1   # 只跑到启动与串口输出；QEMU 内 Ctrl-A X 退出
./scripts/run-stage.sh m1   # QEMU 启动到 banner 后停机；Ctrl-A X 退出
./scripts/run-stage.sh m2   # 直接输出，可截图
./scripts/run-stage.sh m3   # 直接输出，可截图
./scripts/run-stage.sh m4   # 进入交互后输入 t、t、t、i，再 q
```

（`m1` 等价于 `cd jupiter-mk && make run STAGE=m1`。）

## 保存日志（可选，便于复现）

```bash
./scripts/run-stage.sh m2 | tee logs/m2.log
./scripts/run-stage.sh m3 | tee logs/m3.log
# 交互式的 m1/m4 直接用终端截图即可；或在终端里用 script 录制
```

## 截图规范

- 浅色终端、等宽字体；截图包含命令本身，裁掉窗口边框与编译日志；
- M1 截 OpenSBI + banner；M2 截 `[L2]…[PA]`；M3 截三轮 ecall；M4 截 3 个 tick 切换与 PID 1→2；
- 图题放在图下方（中文 + 英文），正文写"如图 X 所示"。

## M1 启动链路：用 Day7/chain 复现

```bash
cd ~/rCore-Tutorial-Camp/Day7/chain
./build.sh
```

四步：`rustc` 生成 `add3.s` → 去 `.attribute` → `riscv64-unknown-elf-gcc` 汇编链接（`runtime.S` + `add3_gcc.s`）→ QEMU 运行。

链路逐段对应：

| 阶段 | 位置 | 证据 |
|---|---|---|
| QEMU 载入 ELF，OpenSBI（M-mode）初始化 | `-bios default` | OpenSBI banner、`Domain0 Next Address: 0x80200000` |
| 跳到 S-mode 入口 | `linker.ld`：`ENTRY(_start)`、`. = 0x80200000` | `readelf -h add3.elf` 的 Entry = 0x80200000 |
| 入口汇编 | `runtime.S`：`_start` 设栈后 `call main` | 能进入 `main` |
| Rust 程序 | `add3.rs`：`print_int(6)` | 输出 `6` |
| 串口输出 | `runtime.S`：`putchar` 用 legacy SBI `ecall`（a7=1） | 屏幕上的 `6` |
| 关机 | `runtime.S`：`a7=8` 的 SBI shutdown | QEMU 正常退出 |

备选：`cd jupiter-mk && make run STAGE=m1`（输出内核 banner 后停机，`STAGE=m1` 是本次新增的开关）。

说明：论文 3.2 中“缺程序入口地址 → 跳转到地址 0 → 无输出”的亲历，在 QEMU `-kernel` 直接加载 ELF 时不一定能复现（我实测把 entry 改成 0 仍打印 `6`，QEMU/OpenSBI 仍会走到 0x80200000）。如果这段要保留，建议写成“真机/U-Boot 启动路径下”的现象，或按你实际遇到的那条路径描述。


---

## 工程线迁移说明

- 内核主工程线已迁至 **Self-OS**（`github.com/QewbieJam/Self-OS`，私有仓库，由 `Day10/no-std-lab` 起步）。
- 本仓库（rCore-Tutorial-Camp）保留：学习实验（Day1–Day10）、里程碑记录（本文件）、`milestones/` 证据与脚本。
- 后续内核开发在 Self-OS 进行，节点与验收见其 `ROADMAP.md` / `PROGRESS.md`；本文件只记录已完成的里程碑与证据。
