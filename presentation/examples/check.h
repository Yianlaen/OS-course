#ifndef PRESENTATION_CHECK_H
#define PRESENTATION_CHECK_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Pthreads return the error number directly; errno is not the interface. */
static inline void check_pthread(int rc, const char *operation)
{
    if (rc != 0) {
        fprintf(stderr, "%s: %s\n", operation, strerror(rc));
        exit(EXIT_FAILURE);
    }
}

/* Evaluate calls even in builds using -DNDEBUG. */
#define PC(call) check_pthread((call), #call)

#endif
