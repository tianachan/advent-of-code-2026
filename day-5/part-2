use std::collections::HashSet;
use itertools::{repeat_n, Itertools};
use std::collections::VecDeque;


fn main() {
    let ex = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let input = "";

    let used_input = input;
    
    let buttons: Vec<&str> = used_input.split_whitespace().collect();
    
    let mut num = 0;
    
    let mut possible_numbers = HashSet::new();

    let mut queue = VecDeque::new();
    
    let mut curr = 0;
    
    queue.push_back(0);
    
    while let Some(curr) = queue.pop_front()  {
        for b in &buttons {
            num = curr;
            if &b[1..2] == "*" {
                    num = num * b[2..3].parse::<i32>().unwrap();
                }
                else if &b[1..2] == "/" {
                    num = num / b[2..3].parse::<i32>().unwrap();
                }
                else if b.len() > 4 && &b[2..4] == "->" {
                    num = (num.to_string().replace(&b[1..2], &b[4..5])).parse::<i32>().unwrap();
                }
                else if *b == "[oct]" {
                    num = format!("{:o}", num).parse::<i32>().unwrap();
                }
                else if *b == "[bksp]" {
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
            if !possible_numbers.contains(&num) && num <= 9999 {
                possible_numbers.insert(num);
                queue.push_back(num);
            }
        }
    }
        
    
    
    // println!("{:?}", possible_numbers);
    
    let total: i32 = possible_numbers.iter().sum();
    
    
    
    println!("{}", total);
}
