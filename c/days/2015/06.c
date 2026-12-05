#include "puzzle.h"

#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#define grid_width 125
#define grid_size 125 * 1000

#define big_grid_size 1000 * 1000

void increase_big(int16_t* data, size_t x_min, size_t x_max, size_t y_min, size_t y_max, int8_t mod)
{
    for (size_t i = y_min; i != y_max + 1; i++) {
        for (size_t j = x_min; j != x_max + 1; j++) {
            size_t index = (i * 1000) + j;
            data[index] += mod;
            if (data[index] < 0)
                data[index] = 0;
        }
    }
}

#define ITER(op)                                      \
    for (size_t i = y_min; i != y_max + 1; i++) {     \
        for (size_t j = x_min; j != x_max + 1; j++) { \
            size_t index = (i * grid_width) + j / 8;  \
            char mask = 1 << (j % 8);                 \
            op;                                       \
        }                                             \
    }

void turn_on(char* data, size_t x_min, size_t x_max, size_t y_min, size_t y_max)
{
    ITER(data[index] |= mask);
}

void turn_off(char* data, size_t x_min, size_t x_max, size_t y_min, size_t y_max)
{
    ITER(data[index] &= ~mask);
}

void toggle(char* data, size_t x_min, size_t x_max, size_t y_min, size_t y_max)
{
    ITER(data[index] ^= mask);
}

typedef struct Operation {
    int16_t type;
    int16_t min_x;
    int16_t max_x;
    int16_t min_y;
    int16_t max_y;
} Operation;

Operation get_operation(char* line)
{
    Operation res;
    char* pos;
    if ((pos = strstr(line, "toggle")) != 0) {
        res.type = 2;
        pos = line + 7;
    } else if ((pos = strstr(line, "on")) != 0) {
        res.type = 1;
        pos = line + 8;
    } else if ((pos = strstr(line, "off")) != 0) {
        res.type = -1;
        pos = line + 9;
    }

    res.min_y = atoi(pos);
    pos = strchr(pos, ',') + 1;
    res.min_x = atoi(pos);
    pos = strchr(pos, 't') + 8;
    res.max_y = atoi(pos);
    pos = strchr(pos, ',') + 1;
    res.max_x = atoi(pos);

    int tmp;
    if (res.max_x < res.min_x) {
        tmp = res.min_x;
        res.min_x = res.max_x;
        res.max_x = tmp;
    }
    if (res.max_y < res.min_y) {
        tmp = res.min_y;
        res.min_y = res.max_y;
        res.max_y = tmp;
    }

    return res;
}

int puzzle_1(void)
{
    char* data = malloc(grid_size * sizeof(char));
    for (size_t i = 0; i != grid_size; i++)
        data[i] = 0;

    char* line = NULL;
    size_t s;

    while (getline(&line, &s, stdin) != -1) {
        Operation op = get_operation(line);

        switch (op.type) {
        case 2:
            toggle(data, op.min_x, op.max_x, op.min_y, op.max_y);
            break;
        case 1:
            turn_on(data, op.min_x, op.max_x, op.min_y, op.max_y);
            break;
        case -1:
            turn_off(data, op.min_x, op.max_x, op.min_y, op.max_y);
            break;
        }
    }

    size_t res = 0;
    for (size_t i = 0; i != grid_size; i++) {
        char value = data[i];
        for (size_t j = 0; j < CHAR_BIT * sizeof(char); j++) {
            if ((1 & value) == 1)
                ++res;
            value >>= 1;
        }
    }

    free(data);
    free(line);

    return res;
}

int puzzle_2(void)
{
    int16_t* data = malloc(big_grid_size * sizeof(int16_t));
    for (size_t i = 0; i != big_grid_size; i++)
        data[i] = 0;

    char* line = NULL;
    size_t s;

    while (getline(&line, &s, stdin) != -1) {
        Operation op = get_operation(line);

        increase_big(data, op.min_x, op.max_x, op.min_y, op.max_y, op.type);
    }

    size_t res = 0;
    for (size_t i = 0; i != big_grid_size; i++) {
        res += data[i];
    }

    free(data);
    free(line);

    return res;
}
