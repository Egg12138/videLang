module math {
    pub fn add(a: int, b: int) -> int {
        return a + b;
    }
    
    pub fn subtract(a: int, b: int) -> int {
        return a - b;
    }
    
    fn private_helper(x: int) -> int {
        return x * 2;
    }
}