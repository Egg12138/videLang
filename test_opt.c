#include <stdio.h>
#include <stdbool.h>
#include <string.h>

void main();
void main() {
    long x = (2 + (3 * 4));
    long y = (10 / (5 - 3));
    long z = ((1 + 2) * (3 + 4));
    printf("2 + 3 * 4 =""\n");
    printf("%ld\n", x);
    printf("10 / (5 - 3) =""\n");
    printf("%ld\n", y);
    printf("(1 + 2) * (3 + 4) =""\n");
    printf("%ld\n", z);
    printf("Before return""\n");
    return;
    printf("This should never print""\n");
return 0;
}

