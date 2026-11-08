use core::ffi::CStr;

use alloc::sync::Arc;
use ostd::mm::{FallibleVmRead, VmWriter};

use crate::error::{Errno, Error, Result};
use crate::process::Process;
use crate::syscall::SyscallReturn;

pub fn handle_extra_syscall(
    syscall_number: usize,
    args: &[usize; 6],
    current_process: &Arc<Process>,
) -> Result<SyscallReturn> {
    if syscall_number != 300 {
        return Err(Error::new(Errno::ENOSYS));
    }

    let mut buffer = [0u8; 256];
    current_process
        .memory_space()
        .vm_space()
        .reader(args[0], buffer.len())
        .map_err(|_| Error::new(Errno::EFAULT))?
        .read_fallible(&mut VmWriter::from(&mut buffer[..]))
        .map_err(|_| Error::new(Errno::EFAULT))?;
    let name = CStr::from_bytes_until_nul(&buffer)
        .map_err(|_| Error::new(Errno::ENAMETOOLONG))?
        .to_str()
        .map_err(|_| Error::new(Errno::EINVAL))?;

    let binary = crate::progs::lookup_progs(name)?;
    let child = do_spawn(binary, current_process).ok_or(Error::new(Errno::ENOMEM))?;
    child.run();
    Ok(SyscallReturn(child.pid() as _))
}

pub fn do_spawn(program: &[u8], current_process: &Arc<Process>) -> Option<Arc<Process>> {
    let child = Process::new(program);
    child.setup_parent(current_process);
    Some(child)
}
