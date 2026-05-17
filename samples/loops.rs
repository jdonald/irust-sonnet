fn main() {
    let mut sum = 0;
    for i in 1..=10 {
        sum += i;
    }
    println!("{}", sum);

    for i in 0..5 {
        println!("{}", i * i);
    }

    let mut product = 1;
    for i in 1..=5 {
        product *= i;
    }
    println!("{}", product);
}
