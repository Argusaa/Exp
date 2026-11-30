#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{exit, write};

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Custom application is running in user mode.");
    write(1, b"Custom application called sys_write directly.\n");
    let _ = exit(7);
    0
}
