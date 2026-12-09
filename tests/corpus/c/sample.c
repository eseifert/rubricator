/* A sample that tries the corners of C. */
#include <stdio.h>
#include "local.h"
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#if 0
disabled code
#endif

typedef struct point { int x, y; } point_t;
static const size_t N = 0x10u;
extern _Atomic int counter;
enum color { RED, GREEN = 2 };

// A function definition with a comment between its parts.
static inline int /* why */ add(int a, int b)
{
    uint32_t mask = 0777 | 0b101 | 1UL;
    double d = 1.5e-3, e = .5f, f = 1e10L;
    char c = 'x', nl = '\n', *s = "tab\t\"quoted\" \x41";
    wchar_t w = L'w';
label:
    for (int i = 0; i < N; i++) {
        if (i % 2) continue; else break;
    }
    switch (a) { case 1: return -1; default: goto label; }
    FILE *fp = fopen("x", "r");
    bool ok = true && !false;
    return MAX(a, b) + sizeof(point_t) + (int) d;
}

int main(int argc, char **argv);
