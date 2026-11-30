use core::arch::asm;

use crate::config::*;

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
