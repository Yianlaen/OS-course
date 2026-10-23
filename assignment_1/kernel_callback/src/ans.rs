use crate::process::Process;
use alloc::sync::Arc;
use ostd::arch::cpu::context::{CpuException, UserContext};
use ostd::sync::SpinLock;
use ostd::user::UserContextApi;

static REG_BRK_ADDR: SpinLock<Option<usize>> = SpinLock::new(None);
static REG_LOAD_ADDR: SpinLock<Option<usize>> = SpinLock::new(None);

pub fn handle_syscall(user_context: &mut UserContext, _process: &Arc<Process>) {
    const SYS_REG_BRK: usize = 1;
    const SYS_REG_LOAD: usize = 2;
    let callback = match user_context.a7() {
        SYS_REG_BRK => &REG_BRK_ADDR,
        SYS_REG_LOAD => &REG_LOAD_ADDR,
        _ => {
            user_context.set_a0(1);
            return;
        }
    };

    let address = user_context.a0();
    let result = {
        let mut stored = callback.lock();
        if stored.is_some() {
            1
        } else {
            *stored = Some(address);
            0
        }
    };
    user_context.set_a0(result);
}

pub fn handle_exception(user_context: &mut UserContext, _process: &Arc<Process>) {
    let exception = user_context
        .take_exception()
        .expect("missing user exception information");

    let callback = match exception.cpu_exception() {
        CpuException::Breakpoint => &REG_BRK_ADDR,
        CpuException::LoadPageFault => &REG_LOAD_ADDR,
        other => panic!("unsupported user exception: {other:?}"),
    };
    let address = {
        let stored = callback.lock();
        *stored
    };
    let address = address.expect("user exception callback is not registered");

    user_context.set_instruction_pointer(address);
}
