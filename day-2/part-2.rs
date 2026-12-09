use std::collections::HashMap;

fn main() {
    let ex1 = "roygbvroygbvroygbv";
    let ex2 = "vrvbvg";
    let input = "";

    let used_input = input;
    let mut total = 0;
    let mut curr = 0;
    let mut prev_char = 1;
    let mut diff = 0;
    
    let mut present_chars = 0;

    let mut freq = HashMap::new();
    freq.insert('r', 0);
    freq.insert('o', 0);
    freq.insert('y', 0);
    freq.insert('g', 0);
    freq.insert('b', 0);
    freq.insert('v', 0);
    
    for c in used_input.chars() {
        freq.entry(c).and_modify(|v| *v += 1).or_insert(1);
    }
    
    
    for c in "rvbgyo".chars() {
        if *freq.get(&c).unwrap() != 0 {
            let tCh = || -> i32 {
            if c == 'r'{return 1;}
            if c == 'o'{return 2;}
            if c == 'y'{return 3;}
            if c == 'g'{return 4;}
            if c == 'b'{return 5;}
            else {return 6;}
        }();
        
        if prev_char < tCh {
            total += tCh - prev_char;
        }
        else {
            total += 6 - prev_char + tCh;
        }
        
        total += (*freq.get(&c).unwrap() - 1) * 6;
        
        prev_char = tCh;
        }
        
    }
    

    
    println!("{}", total);
    

    
}
