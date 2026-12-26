.set noreorder
.macro shim name, wide=0
.globl ee_\name
ee_\name:
 move $8,$sp
 li $9,-16
 and $sp,$sp,$9
 addiu $sp,$sp,-16
 sw $8,0($sp)
 sw $ra,4($sp)
 .if \wide
  # o32 uses register pairs for doubles. n32 uses a single 64-bit GPR.
  dsll32 $4,$4,0
  dsrl32 $4,$4,0
  dsll32 $5,$5,0
  or $4,$4,$5
  dsll32 $6,$6,0
  dsrl32 $6,$6,0
  dsll32 $7,$7,0
  or $5,$6,$7
 .endif
 jal \name
 nop
 .if \wide
  dsra32 $3,$2,0
  sll $2,$2,0
 .endif
 lw $ra,4($sp)
 lw $sp,0($sp)
 jr $ra
 nop
.endm
