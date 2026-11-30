const FD_STDOUT: usize = 1;

pub fn sys_write(fd: usize, buffer: *const u8, length: usize) -> isize {
    match fd {
        FD_STDOUT => {
            let bytes = unsafe { core::slice::from_raw_parts(buffer, length) };
            let string = core::str::from_utf8(bytes).unwrap();
            print!("{}", string);
            length as isize
        }
        _ => panic!("Unsupported fd in sys_write!"),
    }
}
