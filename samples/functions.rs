fn add(a: i64, b: i64) -> i64 {
    return a + b;
}

fn multiply(a: i64, b: i64) -> i64 {
    return a * b;
}

fn square(n: i64) -> i64 {
    return multiply(n, n);
}

fn sum_of_squares(a: i64, b: i64) -> i64 {
    return add(square(a), square(b));
}

fn main() {
    println!("{}", add(3, 4));
    println!("{}", multiply(5, 6));
    println!("{}", square(7));
    println!("{}", sum_of_squares(3, 4));
}
