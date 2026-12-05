#include "puzzle.h"

#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

int is_nice_1(char* str)
{
    int voy_count = 0;
    int twice_ok = 0;

    char lc = 0;
    while (*str != 0) {
        char c = *str;
        if (c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u') {
            voy_count++;
        }
        if (c == lc) {
            twice_ok = 1;
        }

        if ((lc == 'a' && c == 'b') || (lc == 'c' && c == 'd') || (lc == 'p' && c == 'q') || (lc == 'x' && c == 'y')) {
            return 0;
        }

        str += 1;
        lc = c;
    }

    return voy_count >= 3 && twice_ok;
}

int puzzle_1(void)
{
    int res = 0;

    char* line = NULL;
    size_t s;
    while (getline(&line, &s, stdin) != -1) {
        if (is_nice_1(line))
            res++;
    }

    free(line);

    return res;
}

int pair_exists(char* str, char a, char b)
{
    while (*str != 0 && *(str + 1) != 0) {
        if (*str == a && *(str + 1) == b) {
            return 1;
        }
        str += 1;
    }
    return 0;
}

int is_nice_2(char* str)
{
    int ok_pair = 0;
    int ok_between = 0;

    char lc = 0;
    while (*str != 0) {
        char c = *str;
        ok_pair |= pair_exists(str + 1, lc, c);

        char nc = *(str + 1);
        if (nc != 0 && lc == nc) {
            ok_between = 1;
        }
        str += 1;
        lc = c;
    }

    return ok_pair && ok_between;
}

int puzzle_2(void)
{
    int res = 0;

    char* line = NULL;
    size_t s;
    while (getline(&line, &s, stdin) != -1) {
        if (is_nice_2(line)) {
            res++;
        }
    }

    free(line);

    return res;
}
