#include "puzzle.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

typedef struct {
    unsigned int l;
    unsigned int w;
    unsigned int h;
} Size;

Size parse(char* line)
{
    Size res;
    char* pos;
    res.l = atoi(line);
    pos = strchr(line, 'x');
    res.w = atoi(pos + 1);
    pos = strchr(pos + 1, 'x');
    res.h = atoi(pos + 1);

    return res;
}

int smallest(int arr[3])
{
    int smallest = arr[0];
    if (arr[1] < smallest)
        smallest = arr[1];
    if (arr[2] < smallest)
        smallest = arr[2];

    return smallest;
}

int puzzle_1(void)
{
    char* line = NULL;
    size_t s;

    int res = 0;
    while (getline(&line, &s, stdin) != -1) {
        Size size = parse(line);
        int areas[] = { size.l * size.w, size.w * size.h, size.h * size.l };
        res += smallest(areas) + 2 * areas[0] + 2 * areas[1] + 2 * areas[2];
    }

    free(line);
    return res;
}

int puzzle_2(void)
{
    char* line = NULL;
    size_t s;

    int res = 0;
    while (getline(&line, &s, stdin) != -1) {
        Size size = parse(line);
        int perimeters[] = { 2 * (size.l + size.w), 2 * (size.w + size.h), 2 * (size.l + size.h) };
        res += smallest(perimeters) + size.l * size.w * size.h;
    }

    free(line);
    return res;
}
