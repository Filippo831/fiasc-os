#[repr(C, packed)]
struct DescriptorTablePointer {
    limit: u16,
    base: u64,
}

#[repr(C, packed)]
struct TaskStateSegment {
    pub reserved_1: u32,
    priviledge_stack_table: [u64; 3], //RSPX
    reserved_2: u64,
    pub interrupt_stack_table: [u64; 7], //ISP
    reserved_4: u64,
    reserved_5: u16,
    pub iomap_base: u16,
}

impl TaskStateSegment {
    pub const fn new() -> Self {
        Self {
            reserved_1: 0,
            priviledge_stack_table: [0; 3],
            reserved_2: 0,
            interrupt_stack_table: [0; 7],
            reserved_4: 0,
            reserved_5: 0,
            iomap_base: core::mem::size_of::<TaskStateSegment>() as u16,
        }
    }

    fn assign_double_stack_fault_addr(
        &mut self,
        _double_stack_fault_addr: *const [u8; STACK_SIZE],
    ) {
        self.interrupt_stack_table[0] = _double_stack_fault_addr as u64;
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
    pub fn new() -> Self {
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
    }
}
