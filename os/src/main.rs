#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[macro_use]
mod console;

use console::sys_exit;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
extern "C" fn _start() {
    println!("Hello, world!");
    sys_exit(0);
}
