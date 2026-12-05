CC = gcc 
CFLAGS = -O3 -Wall

build/run: main.c puzzle.h
	$(CC) $(CFLAGS) $< -I . -o $@

build/%.so: days/%.c puzzle.h  lib/*.h ext/*.h
	mkdir -p $(dir $@)
	$(CC) $(CFLAGS) -shared -fPIC $< -I .  -o $@
