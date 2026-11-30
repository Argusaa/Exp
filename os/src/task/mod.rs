mod context;
mod switch;
#[allow(clippy::module_inception)]
mod task;

use core::cell::{RefCell, UnsafeCell};
use core::mem::MaybeUninit;

use crate::config::MAX_APP_NUM;
use crate::loader::{get_num_app, init_app_cx};
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

pub use context::TaskContext;

pub struct TaskManager {
    num_app: usize,
    inner: RefCell<TaskManagerInner>,
}

struct TaskManagerInner {
    tasks: [TaskControlBlock; MAX_APP_NUM],
    current_task: usize,
}

struct SyncCell<T>(UnsafeCell<MaybeUninit<T>>);

unsafe impl<T> Sync for SyncCell<T> {}

static TASK_MANAGER: SyncCell<TaskManager> = SyncCell(UnsafeCell::new(MaybeUninit::uninit()));

fn task_manager() -> &'static TaskManager {
    unsafe { (*TASK_MANAGER.0.get()).assume_init_ref() }
}

pub fn init() {
    let num_app = get_num_app();
    if num_app > MAX_APP_NUM {
        panic!("Too many applications!");
    }
    let mut tasks = [TaskControlBlock {
        task_cx_ptr: 0,
        task_status: TaskStatus::UnInit,
    }; MAX_APP_NUM];
    for (index, task) in tasks.iter_mut().enumerate().take(num_app) {
        task.task_cx_ptr = init_app_cx(index) as *const _ as usize;
        task.task_status = TaskStatus::Ready;
    }

    let manager = TaskManager {
        num_app,
        inner: RefCell::new(TaskManagerInner {
            tasks,
            current_task: 0,
        }),
    };
    unsafe {
        (TASK_MANAGER.0.get() as *mut TaskManager).write(manager);
    }
}

impl TaskManager {
    fn run_first_task(&self) {
        let next_task_cx_ptr2 = {
            let mut inner = self.inner.borrow_mut();
            inner.tasks[0].task_status = TaskStatus::Running;
            inner.tasks[0].get_task_cx_ptr2()
        };
        let unused: usize = 0;
        unsafe {
            __switch(&unused as *const usize, next_task_cx_ptr2);
        }
    }

    fn mark_current_suspended(&self) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        inner.tasks[current].task_status = TaskStatus::Ready;
    }

    fn mark_current_exited(&self) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        inner.tasks[current].task_status = TaskStatus::Exited;
    }

    fn find_next_task(&self) -> Option<usize> {
        let inner = self.inner.borrow();
        let current = inner.current_task;
        (current + 1..current + self.num_app + 1)
            .map(|id| id % self.num_app)
            .find(|id| inner.tasks[*id].task_status == TaskStatus::Ready)
    }

    fn run_next_task(&self) {
        if let Some(next) = self.find_next_task() {
            let (current_ptr, next_ptr) = {
                let mut inner = self.inner.borrow_mut();
                let current = inner.current_task;
                inner.tasks[next].task_status = TaskStatus::Running;
                inner.current_task = next;
                (
                    inner.tasks[current].get_task_cx_ptr2(),
                    inner.tasks[next].get_task_cx_ptr2(),
                )
            };
            unsafe {
                __switch(current_ptr, next_ptr);
            }
        } else {
            panic!("All applications completed!");
        }
    }
}

pub fn run_first_task() {
    task_manager().run_first_task();
}

fn run_next_task() {
    task_manager().run_next_task();
}

pub fn suspend_current_and_run_next() {
    task_manager().mark_current_suspended();
    run_next_task();
}

pub fn exit_current_and_run_next() {
    task_manager().mark_current_exited();
    run_next_task();
}
