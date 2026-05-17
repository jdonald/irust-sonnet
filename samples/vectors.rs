fn main() {
    let mut v = vec![1, 2, 3, 4, 5];
    v.push(6);
    v.push(7);

    println!("{}", v.len());

    let i = 0;
    println!("{}", v[i]);

    for item in v {
        println!("{}", item);
    }
}
