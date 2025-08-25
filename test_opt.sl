fn main() -> unit {
    let x = 2 + 3 * 4;
    let y = 10 / (5 - 3);
    let z = (1 + 2) * (3 + 4);
    
    println("2 + 3 * 4 =");
    println(x);
    println("10 / (5 - 3) =");
    println(y);
    println("(1 + 2) * (3 + 4) =");
    println(z);
    
    println("Before return");
    return;
    println("This should never print");
}