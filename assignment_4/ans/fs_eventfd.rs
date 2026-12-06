use ostd::{
    mm::{VmReader, VmWriter},
    sync::{Mutex, MutexGuard, WaitQueue},
};

use crate::error::{Errno, Error, Result};
use crate::fs::FileLike;

const EFD_SEMAPHORE: i32 = 0x1;
const EFD_NONBLOCK: i32 = 0x800;
const MAX_COUNT: u64 = u64::MAX - 1;
const VALUE_SIZE: usize = size_of::<u64>();

pub struct EventFd {
    count: Mutex<u64>,
    changed: WaitQueue,
    semaphore: bool,
    nonblock: bool,
}

impl EventFd {
    pub fn new(initial: u64, flags: i32) -> Result<Self> {
        if initial > MAX_COUNT || flags & !(EFD_SEMAPHORE | EFD_NONBLOCK) != 0 {
            return Err(Error::new(Errno::EINVAL));
        }
        Ok(Self {
            count: Mutex::new(initial),
            changed: WaitQueue::new(),
            semaphore: flags & EFD_SEMAPHORE != 0,
            nonblock: flags & EFD_NONBLOCK != 0,
        })
    }

    fn lock_when(&self, ready: impl Fn(u64) -> bool) -> Result<MutexGuard<'_, u64>> {
        let check = || {
            let count = self.count.lock();
            // A successful check keeps the lock until the caller updates the count.
            ready(*count).then_some(count)
        };
        if self.nonblock {
            check().ok_or_else(|| Error::new(Errno::EAGAIN))
        } else {
            Ok(self.changed.wait_until(check))
        }
    }
}

impl FileLike for EventFd {
    fn read(&self, mut writer: VmWriter) -> Result<usize> {
        if writer.avail() < VALUE_SIZE {
            return Err(Error::new(Errno::EINVAL));
        }
        let mut count = self.lock_when(|count| count > 0)?;
        let value = if self.semaphore { 1 } else { *count };
        writer
            .write_val(&value)
            .map_err(|_| Error::new(Errno::EFAULT))?;
        *count -= value;
        drop(count);
        self.changed.wake_all();
        Ok(VALUE_SIZE)
    }

    fn write(&self, mut reader: VmReader) -> Result<usize> {
        if reader.remain() != VALUE_SIZE {
            return Err(Error::new(Errno::EINVAL));
        }
        let value = reader
            .read_val::<u64>()
            .map_err(|_| Error::new(Errno::EFAULT))?;
        if value == u64::MAX {
            return Err(Error::new(Errno::EINVAL));
        }
        if value != 0 {
            let mut count = self.lock_when(|count| value <= MAX_COUNT - count)?;
            *count += value;
            drop(count);
            self.changed.wake_all();
        }
        Ok(VALUE_SIZE)
    }
}
