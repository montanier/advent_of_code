use std::fs::File;
use std::collections::hash_map::HashMap;
use std::io::{self, BufRead,Result};
use std::str::FromStr;


fn main() {
    let mut map: HashMap<String, u64> = HashMap::new();
    // let file = File::open("test").expect("pif");
    let file = File::open("input").expect("pif");
    let lines = io::BufReader::new(file).lines();
    for line in lines.map_while(Result::ok) {
        *map.entry(line).or_default() += 1;
    }
    let mut count_vec: Vec<_> = map.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    /*
    println!("top 3");
    println!("{}", count_vec[0].0);
    println!("{}", count_vec[0].1);
    println!("{}", count_vec[1].0);
    println!("{}", count_vec[1].1);
    println!("{}", count_vec[2].0);
    println!("{}", count_vec[2].1);
    println!("paf");
    */
    // println!("{}", i32::from_str(count_vec[0].0).unwrap() * i32::from_str(count_vec[1].0).unwrap() * i32::from_str(count_vec[2].0).unwrap())
    println!("{}", i32::from_str(count_vec[count_vec.len() -1].0).unwrap() * i32::from_str(count_vec[count_vec.len() - 2].0).unwrap() * i32::from_str(count_vec[count_vec.len() - 3].0).unwrap())
}

