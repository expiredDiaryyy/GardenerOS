/// 任务上下文：只保存 ra 和 s0~s11，共 13 个寄存器
/// 任务切换不涉及特权级切换，所以不需要保存全部寄存器
#[repr(C)]
pub struct TaskContext {
    ra: usize,
    s: [usize; 12],
}

impl TaskContext {
    /// 构造第一次进入用户态所用的任务上下文：
    /// ra 设为 __restore，任务切换恢复该上下文后就会跳到 __restore
    pub fn goto_restore() -> Self {
        extern "C" {
            fn __restore();
        }
        Self {
            ra: __restore as *const () as usize,
            s: [0; 12],
        }
    }
}
