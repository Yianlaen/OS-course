use alloc::sync::Arc;
use log::debug;

use crate::error::Result;
use crate::process::Process;
use crate::syscall::SyscallReturn;

pub fn sys_eventfd2(
    count: u64,
    flags: i32,
    current_process: &Arc<Process>,
) -> Result<SyscallReturn> {
    debug!("[SYS_EVENTFD2] count:{}, flags: {:x}", count, flags);

    // TODO：创建 EventFd 并登记到本进程文件表。
    let fd = -1;

    Ok(SyscallReturn(fd as _))
}
