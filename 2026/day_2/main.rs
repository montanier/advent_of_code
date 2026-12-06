use std::fs;
use std::collections::hash_map::HashMap;
use std::cmp::Ordering;

const ORDER: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn comp(a: char, b: char) -> Ordering{
    let index_a = ORDER.iter().position(|&r| r == a).unwrap();
    let index_b = ORDER.iter().position(|&r| r == b).unwrap();
    index_a.cmp(&index_b)
}

fn main() {
    
    let mut dist = 0;
    let mut previous = 'r';
    let mut map: HashMap<char, HashMap<char, u64>> = HashMap::new();
    map.insert('r', HashMap::new());
    map.get_mut(&'r').unwrap().insert('r', 6);
    map.get_mut(&'r').unwrap().insert('o', 1);
    map.get_mut(&'r').unwrap().insert('y', 2);
    map.get_mut(&'r').unwrap().insert('g', 3);
    map.get_mut(&'r').unwrap().insert('b', 4);
    map.get_mut(&'r').unwrap().insert('v', 5);
    map.insert('o', HashMap::new());
    map.get_mut(&'o').unwrap().insert('r', 5);
    map.get_mut(&'o').unwrap().insert('o', 6);
    map.get_mut(&'o').unwrap().insert('y', 1);
    map.get_mut(&'o').unwrap().insert('g', 2);
    map.get_mut(&'o').unwrap().insert('b', 3);
    map.get_mut(&'o').unwrap().insert('v', 4);
    map.insert('y', HashMap::new());
    map.get_mut(&'y').unwrap().insert('r', 4);
    map.get_mut(&'y').unwrap().insert('o', 5);
    map.get_mut(&'y').unwrap().insert('y', 6);
    map.get_mut(&'y').unwrap().insert('g', 1);
    map.get_mut(&'y').unwrap().insert('b', 2);
    map.get_mut(&'y').unwrap().insert('v', 3);
    map.insert('g', HashMap::new());
    map.get_mut(&'g').unwrap().insert('r', 3);
    map.get_mut(&'g').unwrap().insert('o', 4);
    map.get_mut(&'g').unwrap().insert('y', 5);
    map.get_mut(&'g').unwrap().insert('g', 6);
    map.get_mut(&'g').unwrap().insert('b', 1);
    map.get_mut(&'g').unwrap().insert('v', 2);
    map.insert('b', HashMap::new());
    map.get_mut(&'b').unwrap().insert('r', 2);
    map.get_mut(&'b').unwrap().insert('o', 3);
    map.get_mut(&'b').unwrap().insert('y', 4);
    map.get_mut(&'b').unwrap().insert('g', 5);
    map.get_mut(&'b').unwrap().insert('b', 6);
    map.get_mut(&'b').unwrap().insert('v', 1);
    map.insert('v', HashMap::new());
    map.get_mut(&'v').unwrap().insert('r', 1);
    map.get_mut(&'v').unwrap().insert('o', 2);
    map.get_mut(&'v').unwrap().insert('y', 3);
    map.get_mut(&'v').unwrap().insert('g', 4);
    map.get_mut(&'v').unwrap().insert('b', 5);
    map.get_mut(&'v').unwrap().insert('v', 6);
    
    let contents = fs::read_to_string("input")
        .expect("Should have been able to read the file");
    
    
    //part 2
    let mut chars: Vec<char> = contents.chars().collect();
    chars.pop();
    println!("{:?}",chars);
    chars.sort_by(|a, b| comp(*a, *b));
    println!("{:?}",chars);

    for instruction in chars{
        if instruction.to_ascii_lowercase() as u8 == 10{
            break;
        }
        //println!("{} -> {}",previous, instruction);
        dist += map[&previous][&instruction];
        previous = instruction;
    }
    println!("{}", dist); 
}

