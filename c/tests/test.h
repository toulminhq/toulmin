#ifndef TOULMIN_TEST_H
#define TOULMIN_TEST_H

/* 외부 프레임워크 없는 assert 기반 자체 테스트 매크로.
   러너의 등록 방식은 Phase 003에서 완성한다. 지금은 카운터 기반 뼈대. */

#include <math.h>
#include <stdio.h>
#include <string.h>

/* main.c에서 정의되는 전역 카운터 */
extern int toulmin_test_checks;
extern int toulmin_test_failures;

#define TOULMIN_CHECK(cond, msg) do {                                        \
        toulmin_test_checks++;                                               \
        if (!(cond)) {                                                  \
            toulmin_test_failures++;                                         \
            fprintf(stderr, "FAIL %s:%d: %s\n", __FILE__, __LINE__, msg); \
        }                                                              \
    } while (0)

#define ASSERT_TRUE(cond)      TOULMIN_CHECK((cond), #cond)
#define ASSERT_FALSE(cond)     TOULMIN_CHECK(!(cond), "!(" #cond ")")
#define ASSERT_NULL(p)         TOULMIN_CHECK((p) == NULL, #p " == NULL")
#define ASSERT_NOT_NULL(p)     TOULMIN_CHECK((p) != NULL, #p " != NULL")
#define ASSERT_PTR_EQ(a, b)    TOULMIN_CHECK((a) == (b), #a " == " #b)
#define ASSERT_STR_EQ(a, b)    TOULMIN_CHECK(strcmp((a), (b)) == 0, #a " == " #b)
#define ASSERT_NEAR(a, b, eps) TOULMIN_CHECK(fabs((a) - (b)) < (eps), #a " ~= " #b)

#endif /* TOULMIN_TEST_H */
