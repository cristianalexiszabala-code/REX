/* libffi mínimo para WebAssembly: solo lo que usa xsystem4. Autor: CAZU
 * Se compila con EMULATE_FUNCTION_POINTER_CASTS: toda llamada indirecta viaja como enteros de
 * 64 bits, así que una sola forma de llamar sirve para cualquier función (y perdona las firmas
 * que no coinciden, que en WebAssembly cortarían el juego). */
#ifndef REX_FFI_H
#define REX_FFI_H
typedef enum { REX_V, REX_I, REX_L, REX_F } rex_ffi_clase;
typedef struct { rex_ffi_clase clase; } ffi_type;
typedef struct { unsigned n; ffi_type **args; ffi_type *ret; } ffi_cif;
typedef enum { FFI_OK = 0, FFI_BAD_TYPEDEF } ffi_status;
#define FFI_DEFAULT_ABI 0
extern ffi_type ffi_type_void, ffi_type_sint32, ffi_type_sint64, ffi_type_float, ffi_type_pointer;
ffi_status ffi_prep_cif(ffi_cif *cif, int abi, unsigned n, ffi_type *ret, ffi_type **args);
void ffi_call(ffi_cif *cif, void *fun, void *ret, void **args);
#endif
