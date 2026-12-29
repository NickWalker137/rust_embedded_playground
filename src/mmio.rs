use core::ptr::{read_volatile, write_volatile};

#[inline]
pub(crate) fn read(address: usize) -> u32 {
    unsafe {
        read_volatile(address as *const u32)
    }
}

#[inline]
pub(crate) fn write(address: usize, value: u32) {
    unsafe {
        write_volatile(address as *mut u32, value);
    }
}

#[inline]
pub(crate) fn modify(
    address: usize,
    mask: u32,
    value: u32,
) {
    write(address, (read(address) & !mask) | (value & mask));
}

#[inline]
pub(crate) fn set_bits(address: usize, mask: u32) {
    write(address, read(address) | mask);
}

#[inline]
pub(crate) fn clear_bits(address: usize, mask: u32) {
    write(address, read(address) & !mask);
}