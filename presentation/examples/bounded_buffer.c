#include <stdbool.h>
#include <pthread.h>
#include "check.h"

enum { CAPACITY = 4, PRODUCERS = 3, CONSUMERS = 2, ITEMS_PER_PRODUCER = 5000 };
static int buffer[CAPACITY];
static int head = 0, tail = 0, used = 0;
static bool closed = false;
static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t can_put = PTHREAD_COND_INITIALIZER;
static pthread_cond_t can_take = PTHREAD_COND_INITIALIZER;

/* All queue fields and both predicates are protected by m. */
static void put(int x)
{
    PC(pthread_mutex_lock(&m));
    while (used == CAPACITY)
        PC(pthread_cond_wait(&can_put, &m));
    buffer[tail] = x;
    tail = (tail + 1) % CAPACITY;
    ++used;
    PC(pthread_cond_signal(&can_take));
    PC(pthread_mutex_unlock(&m));
}

static bool take(int *out)
{
    PC(pthread_mutex_lock(&m));
    while (used == 0 && !closed)
        PC(pthread_cond_wait(&can_take, &m));
    if (used == 0) { /* closed and drained */
        PC(pthread_mutex_unlock(&m));
        return false;
    }
    *out = buffer[head];
    head = (head + 1) % CAPACITY;
    --used;
    PC(pthread_cond_signal(&can_put));
    PC(pthread_mutex_unlock(&m));
    return true;
}

static void *producer(void *arg)
{
    int id = *(int *)arg;
    for (int i = 1; i <= ITEMS_PER_PRODUCER; ++i)
        put(id * ITEMS_PER_PRODUCER + i);
    return NULL;
}

typedef struct { long count; long long sum; } result_t;

static void *consumer(void *arg)
{
    result_t *r = arg; /* One result object per consumer; main reads after join. */
    int x;
    while (take(&x)) {
        ++r->count;
        r->sum += x;
    }
    return NULL;
}

int main(void)
{
    pthread_t producers[PRODUCERS], consumers[CONSUMERS];
    int ids[PRODUCERS];
    result_t results[CONSUMERS] = {0};
    for (int i = 0; i < CONSUMERS; ++i)
        PC(pthread_create(&consumers[i], NULL, consumer, &results[i]));
    for (int i = 0; i < PRODUCERS; ++i) {
        ids[i] = i;
        PC(pthread_create(&producers[i], NULL, producer, &ids[i]));
    }
    for (int i = 0; i < PRODUCERS; ++i)
        PC(pthread_join(producers[i], NULL));

    /* No producer remains. Wake every empty-queue waiter to observe EOF. */
    PC(pthread_mutex_lock(&m));
    closed = true;
    PC(pthread_cond_broadcast(&can_take));
    PC(pthread_mutex_unlock(&m));
    for (int i = 0; i < CONSUMERS; ++i)
        PC(pthread_join(consumers[i], NULL));

    long count = 0;
    long long sum = 0;
    for (int i = 0; i < CONSUMERS; ++i) {
        count += results[i].count;
        sum += results[i].sum;
    }
    const long expected_count = PRODUCERS * ITEMS_PER_PRODUCER;
    const long long expected_sum = (long long)expected_count * (expected_count + 1) / 2;
    printf("items=%ld expected=%ld\n", count, expected_count);
    printf("sum=%lld expected=%lld\n", sum, expected_sum);
    PC(pthread_cond_destroy(&can_take));
    PC(pthread_cond_destroy(&can_put));
    PC(pthread_mutex_destroy(&m));
    return count == expected_count && sum == expected_sum ? EXIT_SUCCESS : EXIT_FAILURE;
}
