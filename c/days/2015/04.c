#include "ext/md5.h"
#include "puzzle.h"

#include <ctype.h>
#include <stdio.h>
#include <string.h>

int puzzle_1(void)
{
    unsigned char data[20] = { 0 };
    unsigned char digest[16];

    unsigned char* s = data;
    char c;
    while ((c = getchar()) != -1) {
        if (!isalnum(c))
            break;
        *s = c;
        s += 1;
    }
    size_t len = (void*)s - (void*)data;
    size_t i = 0;
    while (1) {
        int written = sprintf(s, "%zu", i);

        struct MD5Context ctx;
        MD5Init(&ctx);
        MD5Update(&ctx, data, len + written);

        MD5Final(digest, &ctx);

        if (digest[0] == 0 && digest[1] == 0 && (digest[2] & 0xf0) == 0) {
            return i;
        }

        i++;
    }

    return 0;
}

int puzzle_2(void)
{
    unsigned char data[20] = { 0 };
    unsigned char digest[16];

    unsigned char* s = data;
    char c;
    while ((c = getchar()) != -1) {
        if (!isalnum(c))
            break;
        *s = c;
        s += 1;
    }
    size_t len = (void*)s - (void*)data;
    size_t i = 0;
    while (1) {
        int written = sprintf(s, "%zu", i);

        struct MD5Context ctx;
        MD5Init(&ctx);
        MD5Update(&ctx, data, len + written);

        MD5Final(digest, &ctx);

        if (digest[0] == 0 && digest[1] == 0 && digest[2] == 0) {
            return i;
        }

        i++;
    }

    return 0;
}
