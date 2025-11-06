// AIOS - AI-Powered Operating System
// @os-kernel-developer

#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![cfg_attr(test, test_framework(aios::test_framework))]
#![cfg_attr(test, reexport_test_harness_main = "test_main")]

use core::panic::PanicInfo;
use aios::{println, serial_println};

/// Entry point for the kernel
#[no_mangle]
pub extern "C" fn _start() -> ! {
    // 즉시 전체 화면을 빈 줄로 채워서 깜빡임 제거
    for _ in 0..25 {
        println!("                                                                                ");
    }

    // 화면 상단부터 다시 출력
    println!("");
    println!("  ╔════════════════════════════════════════════════════════════════════════════╗");
    println!("  ║                                                                            ║");
    println!("  ║                       █████╗ ██╗ ██████╗ ███████╗                        ║");
    println!("  ║                      ██╔══██╗██║██╔═══██╗██╔════╝                        ║");
    println!("  ║                      ███████║██║██║   ██║███████╗                        ║");
    println!("  ║                      ██╔══██║██║██║   ██║╚════██║                        ║");
    println!("  ║                      ██║  ██║██║╚██████╔╝███████║                        ║");
    println!("  ║                      ╚═╝  ╚═╝╚═╝ ╚═════╝ ╚══════╝                        ║");
    println!("  ║                                                                            ║");
    println!("  ║                   AI-Powered Operating System v0.1                        ║");
    println!("  ║                                                                            ║");
    println!("  ╚════════════════════════════════════════════════════════════════════════════╝");
    println!("");

    aios::init();

    println!("    [✓] Kernel initialized");
    println!("    [✓] System ready");
    println!("");
    println!("    > Type to test keyboard...");
    println!("");

    // 무한 루프 - 절대 종료되지 않음
    loop {
        x86_64::instructions::hlt();
    }
}

/// Panic handler for non-test builds
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    aios::hlt_loop();
}

/// Panic handler for test builds
#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    aios::test_panic_handler(info)
}
