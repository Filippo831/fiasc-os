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
    pub interrupt_stack_tabel: [u64; 7], //ISP
    reserved_4: u64,
    reserved_5: u16,
    pub iomap_base: u16,
}
