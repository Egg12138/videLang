#include <stdio.h>
#include <stdbool.h>
#include <string.h>

void main();
long math_add(long a, long b);
long math_private_helper(long x);
void main() {
    long result = math_add(5, 3);
    printf("%ld\n", result);
return 0;
}

long math_add(long a, long b) {
    return (a + b);
}

long math_private_helper(long x) {
    return (x * 2);
}

