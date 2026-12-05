#include "puzzle.h"

#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

int run_puzzle(void* handle, int number, float* duration_sec)
{
    puzzle_fn puzzle;
    const char* puzzle_name = number == 1 ? "puzzle_1" : "puzzle_2";
    dlerror();
    puzzle = dlsym(handle, puzzle_name);
    char* error;
    if ((error = dlerror()) != NULL) {
        fprintf(stderr, "%s\n", error);
        exit(1);
    }

    clock_t start_time = clock();
    int res;

    res = puzzle();

    *duration_sec = ((float)(clock() - start_time)) / CLOCKS_PER_SEC;
    return res;
}

int main(int argc, char** argv)
{
    if (argc < 3) {
        fprintf(stderr, "Not enough arguments\n");
        exit(1);
    }
    int year = atoi(argv[1]);
    int day = atoi(argv[2]);
    int puzzle = 0;
    if (argc > 3)
        puzzle = atoi(argv[3]);

    void* handle;
    char* filename = (char*)malloc(11 * sizeof(char));
    sprintf(filename, "%04d/%02d.so", year, day);
    handle = dlopen(filename, RTLD_NOW);
    free(filename);
    if (!handle) {
        fprintf(stderr, "%s\n", dlerror());
        exit(1);
    }
    dlerror();

    float duration;
    const char* fmt = "Year %04d \t Day %02d \t Time: %.2e s \t Puzzle %d: %d\n";
    if (puzzle == 1) {
        duration = 0.f;
        int res = run_puzzle(handle, 1, &duration);
        printf(fmt, year, day, duration, 1, res);
    } else if (puzzle == 2) {
        duration = 0.f;
        int res = run_puzzle(handle, 2, &duration);
        printf(fmt, year, day, duration, 2, res);
    } else {
        fprintf(stderr, "Unhandled puzzle %d", puzzle);
        dlclose(handle);
        exit(1);
    }

    dlclose(handle);
    return 0;
}
