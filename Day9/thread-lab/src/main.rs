use std::sync::{Arc,Mutex};


#[derive(Debug)]
struct AddrSpace {
    pid: u32,
    frames: Vec<u64>,
    satp: u64,
}

impl AddrSpace {
    fn new(pid: u32) -> Self {
        AddrSpace {
            pid,
            frames: Vec::new(),
            satp: 0x8000_0000_0000_0000 | pid as u64,
        }
    }
    fn map(&mut self, frame: u64) {
        self.frames.push(frame);
        println!("  [mm] 映射 frame {frame:#x}, 现在有 {} 页", self.frames.len());
    }
}

impl Drop for AddrSpace {
    fn drop(&mut self) {
        println!(
            "  [drop] 地址空间 pid={} 被释放， 回收 {} 个页框",
            self.pid,
            self.frames.len()
        );
    }
}


struct Thread  {
    tid: u32,
    name: &'static str,             // 胖指针，生命周期：整个程序运行期间
    sepc: u64,                      // RISC-V 的 Supervisor Exception Program Counter（ supervisor 异常程序计数器），一个 CSR（控制和状态寄存器）。保存发生陷入（trap）时正在执行的指令地址, 执行完 trap, 通过 sret 返回原指令地址
    aspace: Arc<Mutex<AddrSpace>>,   // 线程 的 创建
}

impl Thread {
    fn new(tid: u32, name: &'static str, sepc:u64, aspace: Arc<Mutex<AddrSpace>>) -> Self {
        Thread {
            tid,
            name,
            sepc,
            aspace,
        }
    }
    fn run(&self) {
        let a = self.aspace.lock().unwrap();        // 对 Mutex 调用 lock(), 并获取, 失败则 panic
        println!(
            " [run] tid={} name={} sepc={:#x} 共享 pid={} ",
            self.tid, self.name, self.sepc, a.pid
        );
    }
}


fn main() {

    let aspace = Arc::new(Mutex::new(AddrSpace::new(1)));

    let t1 = Thread::new(1, "worker-a", 0x1004, Arc::clone(&aspace));

    let t2 = Thread::new(2, "worker-b", 0x1008, Arc::clone(&aspace));

    t1.run();
    t2.run();

    t1.aspace.lock().unwrap().map(0x8020_0000);
    t2.aspace.lock().unwrap().map(0x8020_1000);


    println!("\n");
    println!("t2 看到的页框数 = {}", t2.aspace.lock().unwrap().frames.len());

}
