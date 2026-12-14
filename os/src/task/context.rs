use crate::trap::trap_return;

/// 任务上下文：保存 ra、sp 和 s0~s11
#[repr(C)]
pub struct TaskContext {
    ra: usize,
    sp: usize,
    s: [usize; 12],
}

impl TaskContext {
    pub fn zero_init() -> Self {
        Self {
            ra: 0,
            sp: 0,
            s: [0; 12],
        }
    }

    /// 第一次进入用户态：切到该任务后跳到 trap_return
    pub fn goto_trap_return(kstack_ptr: usize) -> Self {
        Self {
            ra: trap_return as *const () as usize,
            sp: kstack_ptr,
            s: [0; 12],
        }
    }
}
