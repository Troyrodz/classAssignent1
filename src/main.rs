fn concat_strings(s1: &String, s2: &String) -> String {
    format!("{}{}", s1, s2)
}

fn clone_and_modify(s: &String) -> String {
    let mut out = s.clone();
    out.push_str("World!");
    out
}

#[allow(unused_variables, unused_mut)]
fn sum(total: &mut i32, low: i32, high: i32) {
    *total = 0;
    for i in low..=high {
        *total += i;
    }
}

fn main() {
    //concat_strings
    let s1 = "Hello, ".to_string();
    let s2 = "World!".to_string();
    let result = concat_strings(&s1, &s2);
    println!("{}", result);

    //clone_and_modify
    let s = "Hello, ".to_string();
    let modified = clone_and_modify(&s);
    println!("Original: {}", s);
    println!("Modified: {}", modified);
    //sum
    let mut total = 0;
    sum(&mut total, 0, 100);
    println!("Sum 0..=100 = {}", total);
}
