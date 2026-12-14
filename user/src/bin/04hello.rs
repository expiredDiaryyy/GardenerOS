#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut buf = [0u8; 1024];
    for i in 0..buf.len() {
        buf[i] = b'A' + (i % 26) as u8;
    }
    println!("Hello, lab6!");
    println!("buf first = {}, last = {}", buf[0] as char, buf[1023] as char);
    println!("Test hello OK!");
    0
}
