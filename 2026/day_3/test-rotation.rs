use array2d::Array2D;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let size: usize = args[1].parse().unwrap();

    let dist = 4 ;
    let start_row = (size / 2) - (dist /2);

    for rot in 0..dist {
        let mut map = Array2D::filled_with('.', size, size);
        let start_col = (size / 2) - (dist /2) + rot;
        
        map[(start_row, start_col)] = '#';
        map[(start_row + rot, start_col + dist - rot)] = '#';
        map[(start_row + dist, start_col + dist - 2 * rot )] = '#';
        map[(start_row + dist - rot , start_col - rot)] = '#';

        for line in map.as_rows(){
            println!("{:?}", line);
        }
        println!("---------------");
    }
   

}

