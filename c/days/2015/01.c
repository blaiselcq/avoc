#include "puzzle.h"

#include <stdio.h>
#include <unistd.h>

int puzzle_1(void)
{
    int floor = 0;
    char ch;
    while ((ch = getchar()) != -1) {
        if (ch == '(')
            floor += 1;
        if (ch == ')')
            floor -= 1;
    }
    return floor;
}

int puzzle_2(void)
{
    int floor = 0;
    char ch;
    unsigned int i = 0;
    while ((ch = getchar()) != -1) {
        i += 1;
        if (ch == '(')
            floor += 1;
        if (ch == ')')
            floor -= 1;
        if (floor < 0)
            return i;
    }

    fprintf(stderr, "Basement not reached\n");
    return 0;
}
