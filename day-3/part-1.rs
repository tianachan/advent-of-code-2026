use std::collections::HashMap;

fn main() {
    let ex11 = "#...#
.....
.....
.....
#...#";
    let ex12 = ".#..#
.....
.....
.#..#
.....";
    let ex13 = ".....
.....
.##..
.##..
.....
    ";
    let ex14 = "#.###
.##.#
##.##
.#.#.
.##.#";
    let ex21 = "#..#
.##.
.##.
#..#";
    let input = "";

    let used_input = ex13;
    
    let mut total = 0;

    let grid : Vec<Vec<char>> = used_input.trim().lines().map(|line| line.chars().collect()).collect();
    let mut tree_columns = Vec::new();
    
    // tree_columns stores the column indices where there is a tree
    
    for (r, row) in grid.iter().enumerate() {
        tree_columns.clear();
        println!("{:?}", row);
        for (column, spot) in row.iter().enumerate() {
            println!("{}", column);
            if row[column] == '#' {
                tree_columns.push(column);
            }
        }
        println!("{:?}", tree_columns);
        for i in 0..tree_columns.len() {
            for j in i+1..tree_columns.len() {
                let seg_len = tree_columns[j] - tree_columns[i];
                if r + seg_len < grid.len() && grid[r + seg_len][tree_columns[i]] == '#' && grid[r + seg_len][tree_columns[j]] == '#' {
                    total += 1;
                }
            }
        }
    }

    
    println!("{}", total);
    

    
}
