/* The program is in the flash memory behind the boot program, and its variables are in the 16 KiB of RAM. */
OUTPUT_ARCH(riscv)
ENTRY(_start)
MEMORY { flash (rx) : ORIGIN = 0x20010000, LENGTH = 4M - 64K  ram (rwx) : ORIGIN = 0x80000000, LENGTH = 16K }
SECTIONS {
  .text : { *(.init) *(.text .text.*) *(.rodata .rodata.* .srodata .srodata.*) . = ALIGN(4); } > flash
  .data : { data_start = .; *(.data .data.* .sdata .sdata.*) . = ALIGN(4); data_end = .; } > ram AT > flash
  data_from = LOADADDR(.data);
  .bss (NOLOAD) : { bss_start = .; *(.bss .bss.* .sbss .sbss.* COMMON) . = ALIGN(4); bss_end = .; } > ram
  stack_top = 0x80004000;
}
