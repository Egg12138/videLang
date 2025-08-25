#include <stdio.h>
#include <stdbool.h>
#include <string.h>

void main();
void main() {
    long* numbers = ((long[]){1, 2, 3, 4, 5});
    long first = (numbers)[(0)];
    long third = (numbers)[(2)];
    printf("%ld\n", first);
    printf("%ld\n", third);
    printf("%ld\n", (numbers)[(4)]);
return 0;
}

