use std::collections::VecDeque;


#[derive(Debug)]
enum State { Ready, Running, Exited }

#[derive(Debug)]
struct Pcb {
    pid: u32,
    state: State,
    regs: [u64; 32],
    sepc: u64,          // Supervisor Execution Program Counter, 一个 CSR, 用于记录“Trap 发生时，程序执行到哪”, 通常 sepc + ecall + sret
    stack: Vec<u64>,

    saved_regs: [u64; 32],
    saved_sepc: u64,
}   // 一个 PCB 大小为 560 (296 + 264) 字节，各自段大小分别是 4B, 1B, (3B填充), 256B, 8B, 24B, 两个saved 256B, 8B


struct Ctx {
    regs: [u64; 32],
    sepc: u64,
}

struct Scheduler {
    ready: VecDeque<Pcb>,   // 就绪队列 采用 双端队列 VecDeque，由 std 库提供，两端都能进出 push_back（新任务入队尾） / push_front / pop_back / pop_front（从队首取任务）
    current: Option<Pcb>,
    next_pid: u32,
}   // 一个 Scheduler 大小为 336 字节，三个字段分别是 32B, 296B, 4B, (填充4B)，结构体大小必须是最大对齐的整数倍。

impl Scheduler {
    fn spawn(&mut self) {
        let pid = self.next_pid;
        let mut regs = [0u64; 32];
        regs[10] = pid as u64;
        let sepc = 0x1000 + pid as u64 * 4;

        let pcb = Pcb {
            pid,
            state: State::Ready,
            regs,
            sepc,
            stack: Vec::new(),

            saved_regs: regs,           // ⭐ 初始寄存器
            saved_sepc: 0,
        };
        self.ready.push_back(pcb);  // spawn：新进程进队尾
        self.next_pid += 1;
        println!("spawned {} pcb, state: Ready", pid);
    }

    fn schedule(&mut self) -> bool {

        if let Some(mut cur) = self.current.take() {
            cur.state = State::Ready;
            cur.saved_regs = cur.regs;
            cur.saved_sepc = cur.sepc;

            println!("[save] pid = {}, a0={}", cur.pid, cur.regs[10]);
            self.ready.push_back(cur);
        }
        // ② 从队首取下一个任务
        match self.ready.pop_front() {
            Some(mut next) => {
                next.state = State::Running;
                next.regs = next.saved_regs;
                next.sepc = next.saved_sepc;

                println!("[load] pid = {}, a0 = {}, sepc = {:#x}", next.pid, next.regs[10], next.sepc);
                self.current = Some(next);
                true
            }
            None => false
        }
    }

    fn run(&mut self, max: usize) {
        let mut n =0;
        while n < max && self.schedule() {
            n += 1;
        }
    }
}


fn main() {

    let mut s = Scheduler {
        ready: VecDeque::new(),
        current: None,
        next_pid: 1,
    };

    s.spawn();
    s.spawn();
    s.spawn();

    println!("ready 里有 {} 个", s.ready.len());

    s.run(10);
}
