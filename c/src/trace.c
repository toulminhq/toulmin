#define _POSIX_C_SOURCE 200809L   /* 전 .c 공통 규약 */

#include "internal.h"

#include <stdlib.h>
#include <string.h>

/* n개 노드 슬롯(0 초기화)을 가진 trace를 만든다. ctx는 차용. n==0이면 nodes는 NULL. */
toulmin_trace *toulmin__trace_create(size_t n, toulmin_context *ctx) {
    toulmin_trace *t = malloc(sizeof *t);
    if (!t) return NULL;
    t->nodes = NULL;
    if (n) {
        t->nodes = calloc(n, sizeof *t->nodes);
        if (!t->nodes) { free(t); return NULL; }
    }
    t->len = n;
    t->ctx = ctx;
    return t;
}

/* nodes 배열과 컨테이너만 해제한다 — 엔트리의 문자열/spec/evidence는 차용이라 손대지 않는다
   (evidence 소유권은 toulmin_results가 단독으로 가지며 toulmin_results_destroy에서 1회 해제). */
void toulmin__trace_destroy_internal(toulmin_trace *t) {
    if (!t) return;
    free(t->nodes);
    free(t);
}

const toulmin_trace_entry *toulmin_trace_all(const toulmin_trace *t, size_t *out_len) {
    if (out_len) *out_len = t ? t->len : 0;
    return t ? t->nodes : NULL;
}

const toulmin_trace_entry *toulmin_trace_get(const toulmin_trace *t, const char *name) {
    if (!t || !name) return NULL;
    for (size_t i = 0; i < t->len; i++)
        if (t->nodes[i].name && strcmp(t->nodes[i].name, name) == 0)
            return &t->nodes[i];
    return NULL;
}

toulmin_context *toulmin_trace_ctx(const toulmin_trace *t) {
    return t ? t->ctx : NULL;
}
