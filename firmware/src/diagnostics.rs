use core::ptr::{addr_of, read_volatile, write_volatile};

use cortex_m::register::msp;
use defmt::{error, info};

const STACK_PATTERN: u32 = 0xA55A_3CC3;

extern "C" {
    static _stack_start: u32;
    static _stack_end: u32;
}

pub fn initialize_stack_watermark() {
    let stack_start = addr_of!(_stack_end) as usize;
    let stack_end = addr_of!(_stack_start) as usize;
    let stack_pointer = msp::read() as usize & !3;

    assert!(stack_start < stack_pointer && stack_pointer <= stack_end);

    let mut address = stack_start;
    while address < stack_pointer {
        unsafe {
            write_volatile(address as *mut u32, STACK_PATTERN);
        }
        address += core::mem::size_of::<u32>();
    }
}

pub fn report_stack_watermark() {
    let stack_start = addr_of!(_stack_end) as usize;
    let stack_end = addr_of!(_stack_start) as usize;
    let first_used = (stack_start..stack_end)
        .step_by(core::mem::size_of::<u32>())
        .find(|address| unsafe { read_volatile(*address as *const u32) != STACK_PATTERN })
        .unwrap_or(stack_end);

    let total_bytes = stack_end - stack_start;
    let high_water_bytes = stack_end - first_used;
    let remaining_bytes = first_used - stack_start;

    info!(
        "stack high-water: {} / {} bytes; estimated headroom {} bytes",
        high_water_bytes, total_bytes, remaining_bytes
    );
}

pub fn report_hard_fault(pc: u32, lr: u32, cfsr: u32, hfsr: u32, mmfar: u32, bfar: u32) {
    error!(
        "HardFault pc={=u32:x} lr={=u32:x} CFSR={=u32:x} HFSR={=u32:x} MMFAR={=u32:x} BFAR={=u32:x}",
        pc, lr, cfsr, hfsr, mmfar, bfar
    );
}
