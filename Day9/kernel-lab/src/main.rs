mod cpu;
mod task;
mod trap;

use std::io::{self, Write};

use cpu::{Cpu, TrapContext};
use task::Task;
use crate::task::Scheduler;
use trap::{trap_entry, trap_handler, trap_return};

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
            "" => continue,
            cmd => println!(" Unknown Command \"{cmd}\""),
        }
    }


    
    
}
