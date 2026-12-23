#include <string.h>
#include "ffi.h"
#define MAXIMO 40
typedef long long L;
typedef L (*todo)(L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L,L);

ffi_type ffi_type_void = { REX_V }, ffi_type_sint32 = { REX_I }, ffi_type_sint64 = { REX_L },
	ffi_type_float = { REX_F }, ffi_type_pointer = { REX_I };

ffi_status ffi_prep_cif(ffi_cif *cif, int abi, unsigned n, ffi_type *ret, ffi_type **args)
{
	(void)abi;
	if (n > MAXIMO)
		return FFI_BAD_TYPEDEF;
	cif->n = n;
	cif->args = args;
	cif->ret = ret;
	return FFI_OK;
}

void ffi_call(ffi_cif *cif, void *fun, void *ret, void **args)
{
	L a[MAXIMO] = { 0 };
	for (unsigned i = 0; i < cif->n; i++) {
		if (cif->args[i]->clase == REX_L) {
			memcpy(&a[i], args[i], 8);
		} else {
			unsigned v;
			memcpy(&v, args[i], 4);
			a[i] = v;
		}
	}
	L r = ((todo)fun)(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7],a[8],a[9],
		a[10],a[11],a[12],a[13],a[14],a[15],a[16],a[17],a[18],a[19],
		a[20],a[21],a[22],a[23],a[24],a[25],a[26],a[27],a[28],a[29],
		a[30],a[31],a[32],a[33],a[34],a[35],a[36],a[37],a[38],a[39]);
	if (cif->ret->clase == REX_L)
		memcpy(ret, &r, 8);
	else if (cif->ret->clase != REX_V)
		memcpy(ret, &r, 4);
}
