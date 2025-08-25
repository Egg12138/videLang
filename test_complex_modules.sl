module utils {
    pub fn double(x: int) -> int {
        return x * 2;
    }
    
    pub fn add(a: int, b: int) -> int {
        return a + b;
    }
    
    fn internal_helper(x: int) -> int {
        return x + 42;
    }
}

module math {
    pub fn factorial(n: int) -> int {
        if n <= 1 {
            return 1;
        }
        return n * math::factorial(n - 1);
    }
}

fn main() -> unit {
    let a = utils::double(5);
    let b = utils::add(10, 20);
    let c = math::factorial(5);
    
    println(a);
    println(b);
    println(c);
}