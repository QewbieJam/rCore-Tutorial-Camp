mod cpu;
mod task;
mod trap;

use std::io::{self, Write};

use cpu::{Cpu, TrapContext};
use task::Task;
use crate::task::Scheduler;
use trap::{trap_entry, trap_handler, trap_return};



fn step(cpu: &mut Cpu, sched: &mut Scheduler, user_sp: u64, scause: u64) -> u64 {
    // 从“当前任务”现场取出 sepc
    let (pid, top, sepc) = {
        let cur = sched.current.as_ref().unwrap();
        let sepc = unsafe {
            (*cur.ctx_addr()).sepc
        };
        (cur.pid, cur.stack_top(), sepc)
    };
    cpu.sepc = sepc;
    cpu.scause = scause;
    cpu.stval = 0;
    cpu.sscratch = top;

    // 进内核 → 处理 → 从新任务恢复
    let slot = unsafe {
        trap_entry(cpu, user_sp)
    };
    trap_handler(cpu, slot, sched);
    let next = sched.current.as_ref().unwrap().ctx_addr();
    let pc = trap_return(cpu, next);

    println!("PRINT: Current PID: {} , pc: {:#x}", sched.current.as_ref().unwrap().pid, pc);

    pc
}


fn info(cpu: &Cpu, sched: &Scheduler) {
    println!(" CURRENT PROGRESS");

    // 1. Print Current TASK State - 现场在它自己的栈里
    if let Some(t) = sched.current.as_ref() {
        let ctx = unsafe {
            &*t.ctx_addr()
        };
        println!("当前任务: pid = {}", t.pid);
        println!("  栈底  :      {:#x}", t.stack_top());
        println!("  现场  :      {:#x}  <- (栈底 - 272)", t.ctx_addr() as u64);
        println!("  sepc  :      {:#x}  <- 下次指令开始的位置", ctx.sepc);
        println!(" a0(x10) :     {}", ctx.x[10]);    
    } else {
        println!("当前无任务");
    } 
    // 2. Print Ready Queue - 排队等 CPU 的任务，队头先被调度
    let pids: Vec<String> = sched.ready.iter().map(|t| t.pid.to_string()).collect();
    println!("Ready Queue: [{}]", pids.join(", "));
    // 3. Print CPU Registers' Value
    println!("CPU: sepc={:#x}, scause={:#x}, stval={:#x}", cpu.sepc, cpu.scause, cpu.stval);
    println!("   : sscratch(kernel stack bottom)={:#x}", cpu.sscratch);
    println!("————————————————————————————");
}


fn list() {
    println!(" 可用命令: ");
    println!("  t / timer    触发一次时钟中断 (scause = 5)");
    println!("  s / syscall  触发一次系统调用 (scause = 8)");
    println!("  i / info     查看当前任务 / 就绪队列 / CPU 寄存器");
    println!("  l / list     显示这份命令列表");
    println!("  q / quit     退出");
}


fn main() {

    let mut cpu = Cpu {
        x: [0; 32],
        sstatus: 0x2, // SIE
        sepc: 0x1004, // 假设的随机值
        scause: 0,
        stval: 0,
        sscratch: 0,
    };
    cpu.x[10] = 42;


    let user_sp = 0x1000_0000u64;
    let mut sched = Scheduler::new();
    sched.spawn(Task::new(1, 0x1004));
    sched.spawn(Task::new(2, 0x2004));
    sched.switch();


    let stdin = io::stdin();
    loop {
        print!("> ");
        io::stdout().flush().unwrap();          // print! 后必须 flush()
        let mut line = String::new();
        if stdin.read_line(&mut line).unwrap() == 0 {   // 如果系统读取键盘输入失败了（比如硬件坏了）
            break;                                      // 程序就直接崩溃（Panic）
        }
        match line.trim() {                     // 把字符串最开头和最结尾的空格、换行符（\n）、制表符（\t）全部剪掉
            "quit" | "q" => break,
            "list" | "l" => {
                println!("可用命令:");
                println!("  t / timer    触发一次时钟中断 (scause = 5)");
                println!("  s / syscall  触发一次系统调用 (scause = 8)");
                println!("  i / info     查看当前任务 / 就绪队列 / CPU 寄存器");
                println!("  l / list     显示这份命令列表");
                println!("  q / quit     退出");
            },
            "info" | "i" => {
                info(&cpu, &sched);     // 打印信息
            },
            "t" => {
                step(&mut cpu, &mut sched, user_sp, 5); // 时钟中断
            },
            "s" => {
                step(&mut cpu, &mut sched, user_sp, 8); // 系统调用
            },
            "" => continue,
            cmd => {
                println!(" Unknown Command \"{cmd}\"");
                list();
            },
        }
    }
}
