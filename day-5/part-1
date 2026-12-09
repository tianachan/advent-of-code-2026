use std::collections::HashSet;
use itertools::{repeat_n, Itertools};



fn main() {
    let ex = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let input = "";

    let used_input = input;
    
    let buttons: Vec<&str> = used_input.split_whitespace().collect();
    
    let mut num = 0;
    
    let mut possible_numbers = HashSet::new();
    
    // println!("{:?}", buttons);
        
    for i in 0..4 {
        // println!("{}", i);
        for p in repeat_n(buttons.iter().copied(), i).multi_cartesian_product() {
            // println!("{:?}", p);
            num = 0;
            for b in p {
                if &b[1..2] == "*" {
                    num = num * b[2..3].parse::<i32>().unwrap();
                }
                else if &b[1..2] == "/" {
                    num = num / b[2..3].parse::<i32>().unwrap();
                }
                else if b.len() > 4 && &b[2..4] == "->" {
                    num = (num.to_string().replace(&b[1..2], &b[4..5])).parse::<i32>().unwrap();
                }
                else if b == "[oct]" {
                    num = format!("{:o}", num).parse::<i32>().unwrap();
                }
                else if b == "[bksp]" {
                    if num.to_string().len() == 1 {
                        num = 0;
                    }
                    else {
                        num = num.to_string()[0..(num.to_string().len() - 1)].parse::<i32>().unwrap();
                    }
                }
                else {
                    num = format!("{}{}", num, &b[1..2]).parse::<i32>().unwrap();
                }
                // println!("{}", num);
            }
            // println!("{}", num);
            possible_numbers.insert(num);
            
        }
    }
    
    // println!("{:?}", possible_numbers);
    
    let total: i32 = possible_numbers.iter().sum();
    
    
    
    println!("{}", total);
}
