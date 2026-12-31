/* The program is in the flash memory, and its variables are in the 520 KiB of RAM. */
OUTPUT_ARCH(riscv)
ENTRY(_start)
MEMORY { flash (rx) : ORIGIN = 0x10000000, LENGTH = 4M  ram (rwx) : ORIGIN = 0x20000000, LENGTH = 520K }
SECTIONS {
  .text : { *(.init) *(.text .text.*) *(.rodata .rodata.* .srodata .srodata.*) . = ALIGN(4); } > flash
  .data : { data_start = .; *(.data .data.* .sdata .sdata.*) . = ALIGN(4); data_end = .; } > ram AT > flash
  data_from = LOADADDR(.data);
  .bss (NOLOAD) : { bss_start = .; *(.bss .bss.* .sbss .sbss.* COMMON) . = ALIGN(4); bss_end = .; } > ram
  stack_top = 0x20082000;
}
