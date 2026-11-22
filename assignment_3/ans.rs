use core::time::Duration;

use alloc::collections::{BTreeMap, VecDeque};
use alloc::sync::Arc;
use ostd::cpu::CpuId;
use ostd::sync::{LocalIrqDisabled, SpinLock};
use ostd::task::scheduler::{EnqueueFlags, LocalRunQueue, Scheduler, UpdateFlags};
use ostd::task::{Task, disable_preempt};
use ostd::timer::Jiffies;

use crate::error::{Errno, Error, Result};
use crate::process::Process;
use crate::syscall::SyscallReturn;

pub fn handle_extra_syscall(
    syscall_number: usize,
    args: &[usize; 6],
    current_process: &Arc<Process>,
) -> Result<SyscallReturn> {
    const SYS_SET_PRIORITY: usize = 140;
    const SYS_TIMER: usize = 401;
    const PRIO_PROCESS: usize = 0;
    match syscall_number {
        SYS_SET_PRIORITY => {
            let pid = current_process.pid();
            let [which, who, priority, ..] = *args;
            let priority = priority as i32;
            if which != PRIO_PROCESS || (who != 0 && who != pid) || priority <= 0 {
                return Err(Error::new(Errno::EINVAL));
            }
            do_set_priority(pid, priority as usize)?;
            Ok(SyscallReturn(0))
        }
        SYS_TIMER => {
            do_timer(args[0]);
            Ok(SyscallReturn(0))
        }
        _ => Err(Error::new(Errno::ENOSYS)),
    }
}

// Timer

pub fn do_timer(millis: usize) {
    let deadline = Jiffies::elapsed().as_duration() + Duration::from_millis(millis as u64);
    while Jiffies::elapsed().as_duration() < deadline {
        Task::yield_now();
    }
}

// Per-process time slices

const DEFAULT_SLICE_TICKS: usize = 10;
static PRIORITY_MAP: SpinLock<BTreeMap<usize, usize>, LocalIrqDisabled> =
    SpinLock::new(BTreeMap::new());

pub fn do_set_priority(pid: usize, priority: usize) -> Result<()> {
    if priority == 0 {
        return Err(Error::new(Errno::EINVAL));
    }
    PRIORITY_MAP.lock().insert(pid, priority);
    Ok(())
}

// Round-robin scheduler

pub struct PriorityScheduler {
    run_queue: SpinLock<PriorityRunQueue>,
}

impl Scheduler for PriorityScheduler {
    fn enqueue(&self, runnable: Arc<Task>, _flags: EnqueueFlags) -> Option<CpuId> {
        let process = runnable.data().downcast_ref::<Arc<Process>>();
        let pid = process.map(|process| process.pid());
        let mut run_queue = self.run_queue.disable_irq().lock();
        run_queue.entities.push_back(Entity {
            task: runnable,
            pid,
            remaining_ticks: 0,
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

    fn update_current(&mut self, flags: UpdateFlags) -> bool {
        let Some(current) = self.current.as_mut() else {
            return flags != UpdateFlags::Tick;
        };
        match flags {
            UpdateFlags::Tick => current.tick(),
            UpdateFlags::Exit => {
                if let Some(pid) = current.pid {
                    PRIORITY_MAP.lock().remove(&pid);
                }
                true
            }
            _ => true,
        }
    }

    fn dequeue_current(&mut self) -> Option<Arc<Task>> {
        self.current.take().map(|entity| entity.task)
    }

    fn try_pick_next(&mut self) -> Option<&Arc<Task>> {
        let next = self.entities.pop_front()?;
        if let Some(current_task) = self.current.replace(next) {
            self.entities.push_back(current_task);
        }

        self.current.as_ref().map(|entity| &entity.task)
    }
}

struct Entity {
    task: Arc<Task>,
    pid: Option<usize>,
    remaining_ticks: usize,
}

impl Entity {
    fn tick(&mut self) -> bool {
        if self.remaining_ticks == 0 {
            // A priority change takes effect at the start of the next slice.
            let priorities = PRIORITY_MAP.lock();
            self.remaining_ticks = match self.pid {
                Some(pid) => priorities.get(&pid).copied().unwrap_or(DEFAULT_SLICE_TICKS),
                None => DEFAULT_SLICE_TICKS,
            };
        }
        self.remaining_ticks -= 1;
        self.remaining_ticks == 0
    }
}
