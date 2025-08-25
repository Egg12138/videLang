#include <stdio.h>
#include <stdbool.h>
#include <string.h>

void main();
long factorial(long n);
void main() {
    printf("Hello! What's your name?""\n");
    long name = ({static char buffer[1024];
fgets(buffer, sizeof(buffer), stdin);
buffer[strcspn(buffer, "\n")] = '\0';
(long)buffer;});
    printf("Nice to meet you, ");
    printf("%s\n", (char*)(name));
    long name_len = strlen((char*)(name));
    printf("Your name has ");
    printf("%ld", name_len);
    printf(" characters.""\n");
    long fact = factorial(5);
    printf("5! = ");
    printf("%ld\n", fact);
return 0;
}

long factorial(long n) {
    return ((n <= 1)) ? 1 : (n * factorial((n - 1)));
}

