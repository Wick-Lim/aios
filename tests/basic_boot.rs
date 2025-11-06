// Basic boot test
// @test-engineer

#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_framework(aios::test_framework)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use aios::{println, serial_println};

#[no_mangle]
pub extern "C" fn _start() -> ! {
    test_main();

    loop {}
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    aios::test_panic_handler(info)
}

#[test_case]
fn test_println() {
    serial_println!("test_println output");
    println!("test_println output");
}
