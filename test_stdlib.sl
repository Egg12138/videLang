fn main() -> unit {
    println("Hello! What's your name?");
    let name = input();
    print("Nice to meet you, ");
    println(name as string);
    
    let name_len = len(name);
    print("Your name has ");
    print(name_len);
    println(" characters.");
    
    let fact = factorial(5);
    print("5! = ");
    println(fact);
}

fn factorial(n: int) -> int {
    return if n <= 1 {
        1;
    } else {
        n * factorial(n - 1);
    };
}