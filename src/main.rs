#![no_std] // don't link the Rust standard library
#![no_main] // disabling rust level entry points

use core::panic::PanicInfo;

static HELLO: &[u8] = b"Hello World!";
/// This function is called on panic.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)] //we disable name mangling to ensure that the Rust compiler really outputs a function with the name _start
pub extern "C" fn _start() -> ! {
    let vga_buffer = 0xb8000 as *mut u8;

    for (i, &byte) in HELLO.iter().enumerate() {
        unsafe {
            *vga_buffer.offset(i as isize * 2) = byte;
            *vga_buffer.offset(i as isize * 2 + 1) = 0xb;
        } // The unsafe block is because we cannot prove that the raw pointers that we create are
          // valid. We can create a VGA buffer abstraction here which makes it impossible to do
          // anything wrong and removing the need of the unsafe block.
    }

    loop {}
}
