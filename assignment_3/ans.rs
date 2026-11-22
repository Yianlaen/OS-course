use core::ffi::CStr;

use alloc::{collections::btree_map::BTreeMap, vec};
use log::{debug, info};
use ostd::{mm::{FallibleVmRead, Vaddr, VmWriter}, sync::WaitQueue};

use alloc::{collections::vec_deque::VecDeque, sync::Arc};
use ostd::{
    cpu::CpuId,
    sync::SpinLock,
    task::{
        Task, disable_preempt,
        scheduler::{EnqueueFlags, LocalRunQueue, Scheduler},
    },
};

use crate::process::Process;
use crate::syscall::SyscallReturn;
use crate::{
    error::{Errno, Error, Result},
    process::current_process,
};

pub fn handle_extra_syscall(
    syscall_number: usize,
    args: &[usize; 6],
    current_process: &Arc<Process>,
) -> Result<SyscallReturn> {
    // TODO-DISPATCH：完成两题系统调用分发。
    // 140: sys_set_priority(which: i32, who: i32, priority: i32) -> Result<()>
    // 401: sys_timer(millis: usize) -> Result<()>
    Err(Error::new(Errno::ENOSYS))
}

// ==========================Timer Syscall Implementation==========================

pub fn do_timer(millis: usize) {
    // TODO-TIMER：按请求等待并允许其他进程运行。
    info!("Process requested timer for {} ms", millis);
    // Here you would implement the actual timer functionality.
    // For now, we just log the request.
}

// ==========================Set Priority Syscall Implementation==========================

static PRIORITY_MAP: SpinLock<BTreeMap<usize, usize>> = SpinLock::new(BTreeMap::new());

pub fn do_set_priority(pid: usize, priority: usize) -> Result<()> {
    // TODO-PRIORITY：记录优先级并使其参与实际 RR 时间片。
    info!("Setting priority of process {} to {}", pid, priority);
    // Here you would implement the actual priority setting functionality.
    // For now, we just log the request.
    Ok(())
}

// ==========================Priority Scheduler Implementation==========================

pub struct PriorityScheduler {
    run_queue: SpinLock<PriorityRunQueue>,
}

impl Scheduler for PriorityScheduler {
    fn enqueue(&self, runnable: Arc<Task>, _flags: EnqueueFlags) -> Option<CpuId> {
        let mut run_queue = self.run_queue.disable_irq().lock();
        run_queue.entities.push_back(Entity {
            task: runnable,
            time_slice: TimeSlice::default(),
        });
        None
    }

    fn local_rq_with(&self, f: &mut dyn FnMut(&dyn LocalRunQueue<Task>)) {
        let _guard = disable_preempt();
        let rq = self.run_queue.disable_irq().lock();
        f(&*rq)
    }

    fn mut_local_rq_with(&self, f: &mut dyn FnMut(&mut dyn LocalRunQueue<Task>)) {
        let _guard = disable_preempt();
        let mut rq = self.run_queue.disable_irq().lock();
        f(&mut *rq)
    }
}

impl Default for PriorityScheduler {
    fn default() -> Self {
        Self {
            run_queue: SpinLock::new(PriorityRunQueue::default()),
        }
    }
}

#[derive(Default)]
struct PriorityRunQueue {
    current: Option<Entity>,
    entities: VecDeque<Entity>,
}

impl LocalRunQueue for PriorityRunQueue {
    fn current(&self) -> Option<&Arc<Task>> {
        self.current.as_ref().map(|entity| &entity.task)
    }

    fn update_current(&mut self, flags: ostd::task::scheduler::UpdateFlags) -> bool {
        match flags {
            ostd::task::scheduler::UpdateFlags::Tick => {
                let Some(entity) = self.current.as_mut() else {
                    return false;
                };
                entity.time_slice.elapse()
            }
            _ => true,
        }
    }

    fn dequeue_current(&mut self) -> Option<Arc<Task>> {
        self.current.take().map(|entity| entity.task)
    }

    fn try_pick_next(&mut self) -> Option<&Arc<Task>> {
        if let Some(current_task) = self.current.replace(self.entities.pop_front()?) {
            self.entities.push_back(current_task);
        }

        self.current.as_ref().map(|entity| &entity.task)
    }
}

struct Entity {
    task: Arc<Task>,
    time_slice: TimeSlice,
}

#[derive(Default)]
struct TimeSlice {
    tick: usize,
}

impl TimeSlice {
    const PROCESS_TIME_SLICE: usize = 10;

    fn elapse(&mut self) -> bool {
        self.tick = (self.tick + 1) % Self::PROCESS_TIME_SLICE;

        self.tick == 0
    }
}
