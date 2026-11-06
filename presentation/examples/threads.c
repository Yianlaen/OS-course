#include <pthread.h>
#include "check.h"

typedef struct { int x, y, answer; } job_t;

static void *multiply(void *p)
{
    job_t *j = p;
    j->answer = j->x * j->y;
    return j; /* Caller-owned object; still alive when joined. */
}

static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static long counter = 0;
enum { ITERATIONS = 100000 };

static void *increment(void *unused)
{
    (void)unused;
    for (int i = 0; i < ITERATIONS; ++i) {
        PC(pthread_mutex_lock(&m));
        ++counter;
        PC(pthread_mutex_unlock(&m));
    }
    return NULL;
}

int main(void)
{
    job_t job = {.x = 6, .y = 7};
    pthread_t t;
    void *result;
    PC(pthread_create(&t, NULL, multiply, &job));
    PC(pthread_join(t, &result));
    printf("answer=%d\n", ((job_t *)result)->answer);

    pthread_t workers[2];
    for (int i = 0; i < 2; ++i)
        PC(pthread_create(&workers[i], NULL, increment, NULL));
    for (int i = 0; i < 2; ++i)
        PC(pthread_join(workers[i], NULL));
    printf("counter=%ld expected=%d\n", counter, 2 * ITERATIONS);
    PC(pthread_mutex_destroy(&m));
    return counter == 2 * ITERATIONS ? EXIT_SUCCESS : EXIT_FAILURE;
}
