#define _POSIX_C_SOURCE 200809L   /* strdup — 전 .c 공통 규약 */

#include <toulmin/toulmin.h>

#include <stdlib.h>
#include <string.h>

typedef struct toulmin__map_node {
    char *key;                 /* strdup 소유 */
    void *value;               /* 차용 — Context는 value를 해제하지 않는다 */
    struct toulmin__map_node *next;
} toulmin__map_node;

static void *toulmin__map_get(toulmin_context *self, const char *key) {
    for (toulmin__map_node *n = self->impl; n; n = n->next)
        if (strcmp(n->key, key) == 0) return n->value;
    return NULL;
}

static void toulmin__map_set(toulmin_context *self, const char *key, void *value) {
    for (toulmin__map_node *n = self->impl; n; n = n->next)
        if (strcmp(n->key, key) == 0) { n->value = value; return; }
    toulmin__map_node *n = malloc(sizeof *n);
    if (!n) return;                     /* set은 void — 실패 시 무시(문서화) */
    n->key = strdup(key);
    n->value = value;
    n->next = self->impl;
    self->impl = n;
}

toulmin_context *toulmin_map_context_create(void) {
    toulmin_context *ctx = calloc(1, sizeof *ctx);
    if (!ctx) return NULL;
    ctx->get = toulmin__map_get;
    ctx->set = toulmin__map_set;
    return ctx;
}

void toulmin_map_context_destroy(toulmin_context *ctx) {
    if (!ctx) return;
    toulmin__map_node *n = ctx->impl;
    while (n) { toulmin__map_node *next = n->next; free(n->key); free(n); n = next; }
    free(ctx);
}
