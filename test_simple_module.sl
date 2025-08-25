module test {
    pub fn foo() -> int {
        return 42;
    }
}

fn main() -> unit {
    let x = test::foo();
    println(x);
}