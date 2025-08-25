module math {
    pub fn add(a: int, b: int) -> int {
        return a + b;
    }
    
    fn private_helper(x: int) -> int {
        return x * 2;
    }
}

fn main() -> unit {
    let result = math::add(5, 3);
    println(result);
}