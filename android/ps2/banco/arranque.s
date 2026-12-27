# Arranque libre para probar el motor de PS2 sin la BIOS de Sony: no trae ni una línea de ella. No abre juegos: pinta
# un fondo que cambia, un cuadro que se mueve y un triángulo de colores, y cuenta cuadros en la memoria. Firmado: CAZU
    .set noreorder
    .set noat
    .text
    .globl _start
_start:
    mfc0  $8, $15              # los dos procesadores arrancan aquí: el IOP dice un número menor que 0x59
    slti  $8, $8, 0x59
    bnez  $8, iop
    nop
    b     ee
    nop
iop:
    b     iop
    nop
    .org 0x40
    .org 0x380                 # las llamadas al sistema vuelven solas
    mfc0  $26, $14
    addiu $26, $26, 4
    mtc0  $26, $14
    .word 0x0000040F           # sync.p
    eret
    .org 0x400
ee:
    lui   $8, 0x7040           # sin interrupciones
    mtc0  $8, $12
    .word 0x0000040F
    li    $3, 2                # SetGsCrt(entrelazado, NTSC, cuadro)
    li    $4, 1
    li    $5, 2
    li    $6, 1
    syscall
    nop
    lui   $16, 0xB200          # los registros de la pantalla
    li    $8, 0xFF25
    sd    $8, 0x00($16)        # PMODE
    li    $8, 3
    sd    $8, 0x20($16)        # SMODE2
    li    $8, 0x1400
    sd    $8, 0x70($16)        # DISPFB1
    li    $8, 0x1BF9FF
    dsll  $8, $8, 16
    dsll  $8, $8, 16
    li    $9, 0x0183227C
    or    $8, $8, $9
    sd    $8, 0x80($16)        # DISPLAY1
    lui   $17, 0xA010          # memoria: 0x100000 = cuadros, 0x100010 = vueltas
    sw    $0, 0($17)
    sw    $0, 16($17)
    lui   $18, 0xB000          # la entrada del dibujante
    ori   $18, $18, 0x6000
    la    $4, preparar
    li    $5, 10                # bloques de «preparar»
    bal   mandar
    nop
cuadro:
    la    $4, dibujo           # se copia a la memoria para cambiarle el color y el sitio
    li    $5, 256               # lo que mide «dibujo»
    lui   $6, 0xA011
1:  lw    $8, 0($4)
    sw    $8, 0($6)
    addiu $4, $4, 4
    addiu $5, $5, -4
    bnez  $5, 1b
    addiu $6, $6, 4
    lui   $6, 0xA011
    lw    $8, 0($17)
    andi  $9, $8, 0x7F         # el azul del fondo
    sll   $9, $9, 16
    lui   $10, 0x8000
    or    $9, $9, $10
    ori   $9, $9, 0x2010
    sw    $9, 32($6)  
    andi  $9, $8, 0x1FF        # el cuadro va de izquierda a derecha
    sll   $9, $9, 4
    lui   $10, 0x0640
    or    $10, $10, $9
    sw    $10, 96($6)
    addiu $9, $9, 0x400
    lui   $10, 0x0A40
    or    $10, $10, $9
    sw    $10, 112($6)
    move  $4, $6
    li    $5, 16                # bloques de «dibujo»
    bal   mandar
    nop
    li    $8, 8                # espera la señal de cuadro
    sd    $8, 0x1000($16)
2:  lw    $9, 16($17)          # mientras tanto cuenta vueltas: mide el procesador
    addiu $9, $9, 1
    sw    $9, 16($17)
    ld    $8, 0x1000($16)
    andi  $8, $8, 8
    beqz  $8, 2b
    nop
    lw    $8, 0($17)
    addiu $8, $8, 1
    b     cuadro
    sw    $8, 0($17)
mandar:                        # $4 = de dónde, $5 = cuántos bloques de 16
    .word 0x78880000           # lq $8, 0($4)
    .word 0x7E480000           # sq $8, 0($18)
    addiu $5, $5, -1
    bnez  $5, mandar
    addiu $4, $4, 16
    jr    $31
    nop
    .macro van n
    .word 0x8000 | \n, 0x10000000, 0xE, 0
    .endm
    .macro reg cual, abajo, arriba=0
    .word \abajo, \arriba, \cual, 0
    .endm
    .balign 16
preparar:
    van 9
    reg 0x4C, 0x000A0000       # se pinta donde se muestra
    reg 0x4E, 0x000000A0, 1    # sin profundidad
    reg 0x18, 0
    reg 0x40, 0x027F0000, 0x01BF0000
    reg 0x47, 0x00030000
    reg 0x1A, 1
    reg 0x46, 1
    reg 0x45, 0
    reg 0x00, 6
dibujo:
    van 15
    reg 0x00, 6
fondo:
    reg 0x01, 0x80000000
    reg 0x05, 0
    reg 0x05, 0x1C002800
    reg 0x01, 0x8020C0FF
esquina:
    reg 0x05, 0
esquina2:
    reg 0x05, 0
    reg 0x00, 0x0B             # triángulo con un color en cada punta
    reg 0x01, 0x800000FF
    reg 0x05, 0x02001400
    reg 0x01, 0x8000FF00
    reg 0x05, 0x06000A00
    reg 0x01, 0x80FF0000
    reg 0x05, 0x06001E00
    reg 0x00, 6
