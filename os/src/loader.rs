use core::arch::asm;

use crate::config::*;
use crate::task::TaskContext;
use crate::trap::TrapContext;

#[repr(align(4096))]
#[derive(Copy, Clone)]
struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

#[repr(align(4096))]
#[derive(Copy, Clone)]
struct UserStack {
    data: [u8; USER_STACK_SIZE],
}

static KERNEL_STACK: [KernelStack; MAX_APP_NUM] = [KernelStack {
    data: [0; KERNEL_STACK_SIZE],
}; MAX_APP_NUM];
static USER_STACK: [UserStack; MAX_APP_NUM] = [UserStack {
    data: [0; USER_STACK_SIZE],
}; MAX_APP_NUM];

impl KernelStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + KERNEL_STACK_SIZE
    }

    pub fn push_context(
        &self,
        trap_context: TrapContext,
        task_context: TaskContext,
    ) -> &'static mut TaskContext {
        unsafe {
            let trap_ptr =
                (self.get_sp() - core::mem::size_of::<TrapContext>()) as *mut TrapContext;
            trap_ptr.write(trap_context);
            let task_ptr =
                (trap_ptr as usize - core::mem::size_of::<TaskContext>()) as *mut TaskContext;
            task_ptr.write(task_context);
            &mut *task_ptr
        }
    }
}

impl UserStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + USER_STACK_SIZE
    }
}

fn get_base_i(app_id: usize) -> usize {
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}

pub fn get_num_app() -> usize {
    unsafe extern "C" {
        fn _num_app();
    }
    unsafe { (_num_app as *const () as *const usize).read_volatile() }
}

pub fn load_apps() {
    unsafe extern "C" {
        fn _num_app();
    }
    let num_app_ptr = _num_app as *const () as *const usize;
    let num_app = get_num_app();
    let starts =
        unsafe { core::slice::from_raw_parts(num_app_ptr.add(1), num_app + 1) };
    unsafe {
        asm!("fence.i");
    }

    for app_id in 0..num_app {
        let base = get_base_i(app_id);
        (base..base + APP_SIZE_LIMIT).for_each(|address| unsafe {
            (address as *mut u8).write_volatile(0);
        });
        let source = unsafe {
            core::slice::from_raw_parts(
                starts[app_id] as *const u8,
                starts[app_id + 1] - starts[app_id],
            )
        };
        let destination =
            unsafe { core::slice::from_raw_parts_mut(base as *mut u8, source.len()) };
        destination.copy_from_slice(source);
    }
}

pub fn init_app_cx(app_id: usize) -> &'static TaskContext {
    KERNEL_STACK[app_id].push_context(
        TrapContext::app_init_context(get_base_i(app_id), USER_STACK[app_id].get_sp()),
        TaskContext::goto_restore(),
    )
}
