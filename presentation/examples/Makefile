CC = cc
CFLAGS = -std=c11 -O2 -Wall -Wextra -Wpedantic -Werror
LDLIBS = -pthread
PROGRAMS = threads bounded_buffer

.PHONY: all run clean
all: $(PROGRAMS)

$(PROGRAMS): %: %.c check.h
	$(CC) $(CFLAGS) $< $(LDLIBS) -o $@

run: all
	./threads
	./bounded_buffer

clean:
	rm -f $(PROGRAMS)
