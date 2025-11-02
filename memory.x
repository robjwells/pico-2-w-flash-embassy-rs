/* RP2350 (Pico-2 / 2W)
   XIP Flash is mapped at 0x1000_0000
   SRAM total ~520 KB. We'll reserve 520K here.
*/
MEMORY
{
  FLASH : ORIGIN = 0x10000000, LENGTH = 8M
  RAM   : ORIGIN = 0x20000000, LENGTH = 520K
}

ENTRY(Reset);

SECTIONS
{
  /* Let cortex-m-rt place vectors/text/data correctly; we just provide regions */
}
