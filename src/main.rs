use x86::io;

const SELECTOR_REGISTER: u16 = 0x510;
const DATA_REGISTER: u16 = 0x511;

pub fn select_key(selector: u16) {
    unsafe {
        io::outw(SELECTOR_REGISTER, selector.to_le());
    }
}

pub unsafe fn read_byte_from_fw_cfg(selector: u16) -> u8 {
    unsafe {
        io::outw(SELECTOR_REGISTER, selector.to_le());
        io::inb(DATA_REGISTER)
    }
}

fn main() {
    println!("Hello, world!");
    unsafe { println!("{:02x?}", read_byte_from_fw_cfg(0)) }
}
