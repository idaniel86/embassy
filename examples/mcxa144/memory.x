/* MCXA144: 256 KB flash; 64 KB SRAM = 56 KB system SRAM (RAMA) + 8 KB RAMX0.
 * 0x2000_E000..0x2001_0000 is only an alias of RAMX0 when SYSCON RAMXREMAP
 * enables it (MCXAP100M96FS6RM, SYSCON RAMX0 remap), so do not link into it. */
MEMORY
{
    FLASH : ORIGIN = 0x00000000, LENGTH = 256K
    RAM   : ORIGIN = 0x20000000, LENGTH = 56K
}
    