use std::collections::HashMap;

fn main() {
    let ex1 = "obbvb";
    let ex2 = "roygbv";
    let ex3 = "vbgyor";
    let ex4 = "vvvvvv";
    let input = "";

    let used_input = input;
    let mut total = 0;
    let mut curr = 0;
    let mut prev_char = 1;
    let mut diff = 0;

    // Preprocess
    let mut map = HashMap::new();
    map.insert("r", 1);
    map.insert("o", 2);
    map.insert("y", 3);
    map.insert("g", 4);
    map.insert("b", 5);
    map.insert("v", 6);
    
    
    for c in used_input.chars() {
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

        prev_char = tCh;
    }
    
    println!("{}", total);
    

    
}
