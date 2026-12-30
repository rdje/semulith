/* The program is in the flash memory from address 0 on, and the variables are in RAM. */
ENTRY(_start)
MEMORY { flash (rx) : ORIGIN = 0, LENGTH = 512K  ram (rw) : ORIGIN = 0x20000000, LENGTH = 128K }
SECTIONS {
  .text : { *(.vectors) *(.text .text.*) *(.rodata .rodata.*) . = ALIGN(4); } > flash
  .data : { data_start = .; *(.data .data.*) . = ALIGN(4); data_end = .; } > ram AT > flash
  data_from = LOADADDR(.data);
  .bss (NOLOAD) : { *(.bss .bss.* COMMON) . = ALIGN(4); bss_end = .; } > ram
  stack_top = ORIGIN(ram) + LENGTH(ram);
}
