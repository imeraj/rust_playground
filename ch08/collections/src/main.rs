use std::collections::HashMap;

fn main() {
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    for val in v {
        println!("{val}")
    }

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 50);
    scores.insert(String::from("Yellow"), 100);

    let name = String::from("Blue");
    let score = scores.get(&name).copied().unwrap_or(0);
    println!("Score: {score}");
}
