use std::fs;
use array2d::Array2D;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    let contents = fs::read_to_string(&args[1])
        .expect("Should have been able to read the file");

    let mut size = 0;
    for point in contents.chars() {
        if point == '\n' {
            break;
        }
        size += 1
    }

    let mut map = Array2D::filled_with('.', size, size);

    let mut i = 0;
    let mut j = 0;

    for point in contents.chars() {
        if point == '#' {
            map[(i,j)] = '#';
        }

        if point == '\n' {
            i += 1;
            j = 0;
        }
        else{
            j += 1;
        }
    }
    
    let mut square_count = 0;
    for start_row in 0..map.num_rows()-1 {
        for start_col in 0..map.num_columns()-1 {
            if map[(start_row,start_col)] == '#' {
                //println!("start_row:{} start_col:{}",start_row, start_col);
                let max_dist = std::cmp::min(map.num_rows(), map.num_columns());
                //println!("max dist:{}", max_dist);
                for step in 1..max_dist{
                    //println!("step:{}", step);
                    for rot in 0..step {  
                        //println!("rot:{}", rot);
                        if start_col >= rot  && start_col + step - rot < size  && start_row + step < size{
                            /*
                            println!("start_row:{} start_col:{} step:{} rot:{}", start_row, start_col, step, rot);
                            println!("{}, {}", start_row + rot, start_col + step - rot);
                            println!("{}, {}", start_row + step, start_col + step - 2*rot);
                            println!("{}, {}", start_row + step - rot, start_col - rot);
                            */
                            if map[(start_row + rot, start_col + step - rot)] == '#'
                               && map[(start_row + step, start_col + step - 2*rot)] == '#' 
                               && map[(start_row + step - rot, start_col - rot)] == '#' {
                                square_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{}", square_count);
   

}

