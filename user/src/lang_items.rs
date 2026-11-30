use core::panic::PanicInfo;

#[panic_handler]
fn panic_handler(panic_info: &PanicInfo) -> ! {
    let message = panic_info.message().as_str().unwrap_or("(no message)");

    if let Some(location) = panic_info.location() {
        println!(
            "Panicked at {}:{}, {}",
            location.file(),
            location.line(),
            message
        );
    } else {
        println!("Panicked: {}", message);
    }
    loop {}
}
