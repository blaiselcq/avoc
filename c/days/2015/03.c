#include "lib/btree.h"
#include "puzzle.h"

#include <stdint.h>
#include <stdio.h>
#include <unistd.h>

typedef struct {
    int x;
    int y;
} House;

typedef union {
    House house;
    int64_t data;
} HouseUnion;

int puzzle_1(void)
{
    HouseUnion house;
    house.house.x = 0;
    house.house.y = 0;
    btreenode* houses = btree_init(house.data);

    char ch;
    while ((ch = getchar()) != -1) {
        switch (ch) {
        case '^':
            house.house.x += 1;
            break;
        case 'v':
            house.house.x -= 1;
            break;
        case '>':
            house.house.y += 1;
            break;
        case '<':
            house.house.y -= 1;
            break;
        }
        btree_insert(house.data, houses);
    }

    size_t res = btree_size(houses);
    btree_clean(houses);
    return res;
}

int puzzle_2(void)
{
    HouseUnion house;
    house.house.x = 0;
    house.house.y = 0;
    HouseUnion house_robot = house;
    btreenode* houses = btree_init(house.data);

    char ch;
    size_t i = 0;
    while ((ch = getchar()) != -1) {
        HouseUnion* current_house = i % 2 == 0 ? &house : &house_robot;
        switch (ch) {
        case '^':
            current_house->house.x += 1;
            break;
        case 'v':
            current_house->house.x -= 1;
            break;
        case '>':
            current_house->house.y += 1;
            break;
        case '<':
            current_house->house.y -= 1;
            break;
        }
        btree_insert(current_house->data, houses);
        i += 1;
    }

    size_t res = btree_size(houses);
    btree_clean(houses);
    return res;
}
