use spin::Mutex;

pub const KERNEL_CODE_SELECTOR: u16 = 0x08;
const KERNEL_DATA_SELECTOR: u16 = 0x10;
const TSS_SELECTOR: u16 = 0x18;

#[repr(C, packed)]
pub struct DescriptorTablePointer {
    pub(crate) limit: u16,
    pub(crate) base: u64,
}

#[repr(C, packed)]
struct TaskStateSegment {
    pub reserved_1: u32,
    privilege_stack_table: [u64; 3], //RSPX
    reserved_2: u64,
    pub interrupt_stack_table: [u64; 7], //ISP
    reserved_3: u64,
    reserved_4: u16,
    pub iomap_base: u16,
}

impl TaskStateSegment {
    pub const fn new() -> Self {
        Self {
            reserved_1: 0,
            privilege_stack_table: [0; 3],
            reserved_2: 0,
            interrupt_stack_table: [0; 7],
            reserved_3: 0,
            reserved_4: 0,
            iomap_base: core::mem::size_of::<TaskStateSegment>() as u16,
        }
    }
}

const STACK_SIZE: usize = 4096 * 5;

#[repr(align(16))]
struct AlignedStruct([u8; STACK_SIZE]);

static mut DOUBLE_FAULT_STACK: AlignedStruct = AlignedStruct([0; STACK_SIZE]);

#[repr(C, packed)]
struct Gdt {
    null_descriptor: u64,
    kernel_code: u64,
    kernel_data: u64,
    tss_low: u64,
    tss_high: u64,
}

static mut TSS: TaskStateSegment = TaskStateSegment::new();

impl Gdt {
    pub const fn new() -> Self {
        Self {
            null_descriptor: 0,
            kernel_code: 0x00AF_9A00_0000_FFFF,
            kernel_data: 0x00CF_9200_0000_FFFF,
            tss_low: 0,
            tss_high: 0,
        }
    }
    pub fn init(&mut self) {
        unsafe {
            let start_ptr = core::ptr::addr_of!(DOUBLE_FAULT_STACK.0) as u64;
            let end_ptr = start_ptr + STACK_SIZE as u64;
            TSS.interrupt_stack_table[0] = end_ptr;

            let tss_addr = core::ptr::addr_of!(TSS) as u64;
            let tss_limit = (core::mem::size_of::<TaskStateSegment>() - 1) as u64;

            self.tss_low = (tss_limit & 0xFFFF)
                | ((tss_addr & 0xFFFF) << 16)
                | (((tss_addr >> 16) & 0xFF) << 32)
                | (0x89u64 << 40)
                | (((tss_limit >> 16) & 0xF) << 48)
                | (((tss_addr >> 24) & 0xFF) << 56);
            self.tss_high = (tss_addr >> 32) & 0xFFFFFFFF;
        }
        let gdtr = DescriptorTablePointer {
            limit: (core::mem::size_of::<Gdt>() - 1) as u16,
            base: self as *const Self as u64,
        };

        unsafe {
            core::arch::asm!(
                "lgdt [{}]",
                in(reg) &gdtr,
                options(readonly, nostack, preserves_flags)
            );
        }

        unsafe {
            core::arch::asm!(
                "push {sel}",
                "lea {tmp}, [rip + 2f]",
                "push {tmp}",
                "retfq",
                "2:",
                sel = in(reg) KERNEL_CODE_SELECTOR as u64,
                tmp = lateout(reg) _,
                options(preserves_flags),
            );

            core::arch::asm!(
                "mov ds, {0:x}",
                "mov es, {0:x}",
                "mov ss, {0:x}",
                in(reg) KERNEL_DATA_SELECTOR,
                options(nostack, preserves_flags),
            );
        }

        unsafe {
            core::arch::asm!(
                "ltr {0:x}",
                in(reg) TSS_SELECTOR,
                options(nostack, preserves_flags),
            );
        }
    }
}

static GDT: Mutex<Gdt> = Mutex::new(Gdt::new());

pub fn init() {
    GDT.lock().init();
}
