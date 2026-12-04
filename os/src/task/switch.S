.altmacro
.macro SAVE_SN n
    sd s\n, (\n+1)*8(sp)
.endm
.macro LOAD_SN n
    ld s\n, (\n+1)*8(sp)
.endm

    .section .text
    .globl __switch
__switch:
    # __switch(
    #     current_task_cx_ptr2: &*const TaskContext,
    #     next_task_cx_ptr2: &*const TaskContext
    # )
    # 在当前栈上分配 TaskContext 的空间，并把栈顶指针写到 *a0
    addi sp, sp, -13*8
    sd sp, 0(a0)
    # 保存 ra 和 s0~s11
    sd ra, 0(sp)
    .set n, 0
    .rept 12
        SAVE_SN %n
        .set n, n + 1
    .endr
    # 切换到下一个任务的 TaskContext
    ld sp, 0(a1)
    # 恢复下一个任务的 ra 和 s0~s11
    ld ra, 0(sp)
    .set n, 0
    .rept 12
        LOAD_SN %n
        .set n, n + 1
    .endr
    # 弹掉 TaskContext，sp 指向该任务内核栈上的 TrapContext
    addi sp, sp, 13*8
    ret
