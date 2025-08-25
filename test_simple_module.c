#include <stdio.h>
#include <stdbool.h>
#include <string.h>

void main();
long test_foo();
void main() {
    long x = test_foo();
    printf("%ld\n", x);
return 0;
}

long test_foo() {
    return 42;
}

