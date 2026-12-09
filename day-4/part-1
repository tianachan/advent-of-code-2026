use std::collections::HashMap;

fn main() {
    let ex3 = "rgbrgbrgbr";
    let ex2 = "?rv";
    let ex13 = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    let input = "";

    let used_input = input;

    let mut barcode_total = 0;

    let mut total = 0;

    let grid: Vec<Vec<char>> = used_input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut instr = Vec::new();

    let mut success = false;

    let mut instr_index = 0;

    for (r, row) in grid.iter().enumerate() {
        // println!("{:?}", row);
        for i in 1..row.len() + 1 {
            success = true;
            instr = vec!['?'; i];
            instr_index = 0;
            for &spot in row {
                if spot != '?' {
                    if instr[instr_index] == '?' {
                        instr[instr_index] = spot;
                    } else if instr[instr_index] != spot {
                        success = false;
                        break;
                    }
                }
                instr_index = (instr_index + 1) % i;

                // println!("{:?}", instr);
            }

            if success {
                total += i;
                break;
            }
        }
    }

    println!("{}", total);
}
