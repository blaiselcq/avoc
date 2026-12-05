CC = gcc 
CFLAGS = -O3 -Wall

build/run: main.c puzzle.h
	$(CC) $(CFLAGS) $< -I . -o $@

build/%.so: days/%.c
	mkdir -p $(dir $@)
	$(CC) $(CFLAGS) -shared -fPIC $< -I .  -o $@
