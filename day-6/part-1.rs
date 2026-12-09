use std::collections::HashMap;
use itertools::{repeat_n, Itertools};
use std::collections::VecDeque;


fn main() {
    let ex = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    let input = "";
    
    let used_input = input;
    
    let mut middle = 0;
    
    let mut a: usize;
    let mut b: usize;
    let mut conn = Vec::new();
    
    
    let mut corners = Vec::<usize>::new();
    let mut edges = Vec::<usize>::new();
    
    let mut curr_point: usize;
    
    let mut next_node: usize;
    
    let mut traversed = 0;
    
    let mut traversed_diagonal = 0;
    
    let mut came_from = Vec::<usize>::new();
    let mut to_go = Vec::<usize>::new();
    
    let instr: Vec<&str> = used_input
        .trim()
        .lines()
        .collect();
    
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();
    
    for i in instr {
        a = i.split('-').collect::<Vec<&str>>()[0].trim().parse().unwrap_or(0) as usize;
        conn = i.split('-').collect::<Vec<&str>>()[1].split(',').collect();
        for j in conn {
            b = j.trim().parse().unwrap_or(0) as usize;
            if a != 0 && b != 0 {
                graph.entry(a).or_default().push(b);
                graph.entry(b).or_default().push(a);
            }
        }
    }
    
    let rgraph = graph.clone();
    
    // need to traverse (rgraph.len().sqrt() / 2 + 1).pow(2) nodes
    
    //println!("{:?}", rgraph);
    
    corners = rgraph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect();
        
    //println!("{:?}", corners);
    
    edges = rgraph
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(&k, _)| k)
        .collect();
    
    curr_point = corners[0];
    traversed_diagonal = 1;
    
    while traversed_diagonal < (rgraph.len().isqrt() / 2 + 1) {
        // at a corner point
        println!("curr point {:?}", curr_point);
        println!("togo1 {:?}", to_go);
        // println!("{}", rgraph[]);
        to_go = rgraph[&curr_point].iter().filter(|&&v| !came_from.contains(&v)).copied().collect();
        println!("togo2 {:?}", to_go);
        a = to_go[0];
        b = to_go[1];
        came_from = vec![a, b];
        curr_point = rgraph[&a].iter().copied().find(|v| rgraph[&b].iter().contains(v) && v != &curr_point).unwrap();
        traversed_diagonal += 1;
        // println!("{:}", traversed);
    }
    
    println!("{:?}", graph);
    
    println!("{}", curr_point);
}
