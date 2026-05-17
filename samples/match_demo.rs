fn day_name(day: i64) {
    if day == 1 {
        println!("Monday");
    } else if day == 2 {
        println!("Tuesday");
    } else if day == 3 {
        println!("Wednesday");
    } else if day == 4 {
        println!("Thursday");
    } else if day == 5 {
        println!("Friday");
    } else {
        println!("Weekend");
    }
}

fn grade(score: i64) {
    if score >= 90 {
        println!("A");
    } else if score >= 80 {
        println!("B");
    } else if score >= 70 {
        println!("C");
    } else {
        println!("F");
    }
}

fn main() {
    day_name(1);
    day_name(3);
    day_name(5);
    day_name(7);

    grade(95);
    grade(82);
    grade(71);
    grade(50);
}
