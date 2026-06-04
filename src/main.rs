use x86::io;

const SELECTOR_REGISTER: u16 = 0x510;
const DATA_REGISTER: u16 = 0x511;
const LEGACY_PORTS: [(
    &'static str, /* Name of selector */
    u16,          /* Selector */
    u8,           /* Size of the read result */
); 26] = [
    ("FW_CFG_SIGNATURE", 0x00, 0x4), // We only to support "QEMU" and not read arbitrary strings
    ("FW_CFG_ID", 0x01, 0x4),
    ("FW_CFG_UUID", 0x02, 0x0),
    ("FW_CFG_RAM_SIZE", 0x03, 0x8),
    ("FW_CFG_NOGRAPHIC", 0x04, 0x2),
    ("FW_CFG_NB_CPUS", 0x05, 0x2),
    ("FW_CFG_MACHINE_ID", 0x06, 0x2),
    ("FW_CFG_KERNEL_ADDR", 0x07, 0x4),
    ("FW_CFG_KERNEL_SIZE", 0x08, 0x4),
    ("FW_CFG_KERNEL_CMDLINE", 0x09, 0x4),
    ("FW_CFG_INITRD_ADDR", 0x0a, 0x4),
    ("FW_CFG_INITRD_SIZE", 0x0b, 0x4),
    ("FW_CFG_BOOT_DEVICE", 0x0c, 0x2),
    ("FW_CFG_NUMA", 0x0d, 0x0),
    ("FW_CFG_BOOT_MENU", 0x0e, 0x2),
    ("FW_CFG_MAX_CPUS", 0x0f, 0x2),
    ("FW_CFG_KERNEL_ENTRY", 0x10, 0x4),
    ("FW_CFG_KERNEL_DATA", 0x11, 0x0),
    ("FW_CFG_INITRD_DATA", 0x12, 0x0),
    ("FW_CFG_CMDLINE_ADDR", 0x13, 0x4),
    ("FW_CFG_CMDLINE_SIZE", 0x14, 0x4),
    ("FW_CFG_CMDLINE_DATA", 0x15, 0x0),
    ("FW_CFG_SETUP_ADDR", 0x16, 0x4),
    ("FW_CFG_SETUP_SIZE", 0x17, 0x4),
    ("FW_CFG_SETUP_DATA", 0x18, 0x0),
    ("FW_CFG_FILE_DIR", 0x19, 0x0),
];

pub fn select_key(selector: u16) {
    println!("XX");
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

pub unsafe fn read_word_from_fw_cfg(selector: u16) -> u16 {
    unsafe {
        io::outw(SELECTOR_REGISTER, selector.to_le());
        u16::from_le_bytes([io::inb(DATA_REGISTER), io::inb(DATA_REGISTER)])
    }
}

pub unsafe fn read_dword_from_fw_cfg(selector: u16) -> u32 {
    unsafe {
        io::outw(SELECTOR_REGISTER, selector.to_le());
        u32::from_le_bytes([
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
        ])
    }
}

pub unsafe fn read_qword_from_fw_cfg(selector: u16) -> u64 {
    unsafe {
        io::outw(SELECTOR_REGISTER, selector.to_le());
        u64::from_le_bytes([
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
            io::inb(DATA_REGISTER),
        ])
    }
}

fn main() {
    println!("Hello, world! Setting permissions");
    unsafe {
        println!("Settings permission for selector register...");
        if libc::ioperm(0x510, 4, 1) != 0 {
            panic!("ioperm failed for selector register");
        }
        println!("Settings permission for data register...");
        if libc::ioperm(0x511, 4, 1) != 0 {
            panic!("ioperm failed for data register");
        }
    }
    println!("All set up and ready to go!");
    unsafe {
        for (name, selector, len) in LEGACY_PORTS {
            print!("Reading {name:21} (0x{selector:02x}): ");
            match len {
                0 => println!("variable length, skipping"),
                1 => println!("0x{:02x}", read_byte_from_fw_cfg(selector)),
                2 => println!("0x{:04x}", read_word_from_fw_cfg(selector)),
                4 => println!("0x{:08x}", read_dword_from_fw_cfg(selector)),
                8 => println!("0x{:016x}", read_qword_from_fw_cfg(selector)),
                _ => unreachable!("There is only defined length"),
            };
        }
    }
}
