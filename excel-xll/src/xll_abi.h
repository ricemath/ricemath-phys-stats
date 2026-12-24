/* Own interface declarations; 64-bit Windows only. No Excel SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error This XLL supports only 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The reference union occupies 24 bytes, aligned to 8. The 4-byte type
 * follows at 24; rounding 28 up to the union alignment gives 32 bytes. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeInt 0x0800U
#define xlerrValue 15
#define xlerrNum 36
#define xlerrNA 42
#define xlretSuccess 0
#define xlSpecial 0x4000
#define xlFree (xlSpecial | 0)
#define xlCoerce (xlSpecial | 2)
#define xlGetName (xlSpecial | 9)
#define xlfRegister 149
typedef int (WINAPI *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
