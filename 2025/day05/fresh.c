#include <stdio.h>
#include <stdlib.h>

struct Range {
    unsigned long start;
    unsigned long end;
};

int check_fresh(unsigned long id, struct Range* ptr, int n);
int compare_range(const void* a, const void* b);

int main(int argc, char** argv) {

    /* read the file (piped to stdin) */
    int n;
    fscanf(stdin, "%lu\n", &n);

    // use ptr for traversal
    struct Range* arr = malloc(sizeof(struct Range) * (n + 1));
    struct Range* ptr = arr;
    unsigned long st, ed;
    while (fscanf(stdin, "%lu-%lu", &st, &ed) == 2) {
        ptr->start = st;
        ptr->end = ed;
        ptr++;
    }
    ptr = arr;

    // small nuance in fscanf; st contains our first id
    /* part 1 */
    int total = check_fresh(st, ptr, n);
    unsigned long id;
    while (fscanf(stdin, "%lu", &id) == 1) {
        total += check_fresh(id, ptr, n);
    }
    printf("part 1: %d\n", total);

    /* part 2 */
    // sort by range start points (ascending)
    qsort(arr, n, sizeof(struct Range), compare_range);

    unsigned long mag = 0;
    unsigned long mStart = arr->start;
    unsigned long mEnd = arr->end;
    for (int i = 1; i < n; i++) {
        // if there is overlap, extend range (if necessary)
        if ((arr + i)->start <= mEnd) {
            if ((arr + i)->end > mEnd) {
                mEnd = (arr + i)->end;
            }
        } else { // it is a separate range, reset
            mag += (mEnd - mStart + 1UL);
            mStart = (arr + i)->start;
            mEnd = (arr + i)->end;
        }
    }
    mag += (mEnd - mStart + 1UL);

    printf("part 2: %lu\n", mag);

    free(arr);
    return 0;    
}

int compare_range(const void* a, const void* b) {
    struct Range* ar = (struct Range*) a;
    struct Range* br = (struct Range*) b;
    if (ar->start < br->start) {
        return -1;
    } else if (ar->start > br->start) {
        return 1;
    }
    return 0;
}

int check_fresh(unsigned long id, struct Range* ptr, int n) {
    for (int i = 0; i < n; i++) {
        if (id <= ptr->end && id >= ptr->start) {
            return 1;
        }
        ptr++;
    }
    return 0;
}