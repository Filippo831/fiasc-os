OUTPUT_FORMAT(elf64-x86-64)

ENTRY(_start)

PHDRS {
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS {
    . = 0xffffffff80000000;

    .text ALIGN(CONSTANT(MAXPAGESIZE)) : {
        *(.text .text.*) 
    } :text

    .rodata ALIGN(CONSTANT(MAXPAGESIZE)) : {
        *(.rodata .rodata.*) 
        KEEP(*(.requests_start_marker))
        KEEP(*(.requests))
        KEEP(*(.requests_end_marker))
    }:rodata

    .data ALIGN(CONSTANT(MAXPAGESIZE)) : {
        *(.data .data.*)
    } :data

    .bss ALIGN(CONSTANT(MAXPAGESIZE)) : {
        *(.bss .bss.*)
        *(COMMON)
    } :data

    /DISCARD/ : {
        *(.eh_frame*)
        *(.note .note.*)
    }
}

