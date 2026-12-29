#![deny(warnings)]
#![no_main]
#![no_std]

extern crate cortex_m_rt;
extern crate panic_halt;

use cortex_m_rt::{entry, exception};

#[exception(trampoline = false)]
unsafe fn HardFault() -> ! {
    loop {}
}

#[entry]
fn foo() -> ! {
    loop {}
}
