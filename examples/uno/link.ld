/* The program is in the program memory from address 0 on. The variables are in the 2 KiB of RAM, for which the tools count from 0x800000. */
ENTRY(_start)
MEMORY { flash (rx) : ORIGIN = 0, LENGTH = 32K - 512  ram (rw) : ORIGIN = 0x800100, LENGTH = 2K }
SECTIONS {
  .text : { *(.init) *(.text .text.*) . = ALIGN(2); } > flash
  .data : { data_start = .; *(.data .data.*) *(.rodata .rodata.*) . = ALIGN(2); data_end = .; } > ram AT > flash
  data_from = LOADADDR(.data);
  .bss (NOLOAD) : { *(.bss .bss.* COMMON) . = ALIGN(2); bss_end = .; } > ram
  stack_top = 0x8008FF;
}
