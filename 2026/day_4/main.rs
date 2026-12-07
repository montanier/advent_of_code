use std::fs;
use std::fs::File;
use std::collections::HashSet;
use std::env;
use std::process;
use std::io::{self, BufRead};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = File::open(&args[1]).expect("pif");
    let lines = io::BufReader::new(file).lines();

    let mut total_instructions = 0;

    for contents in lines.map_while(Result::ok) {

        let mut to_match: Vec<char> = contents.chars().collect();
        if let Some(index) = to_match.iter().position(|value| *value == '\n') {
            to_match.swap_remove(index);
        }
        //println!("{:?}",to_match);

        let mut uniques = to_match.clone();

        //clear all '?'
        let mut found = true;
        while found {
            found = false;
            if let Some(index) = uniques.iter().position(|value| *value == '?') {
                found = true;
                uniques.swap_remove(index);
            }
        }

        let uniques = uniques.into_iter()
            .map(|ch| ch)
            .collect::<HashSet<char>>()
            .into_iter()
            .collect::<Vec<char>>();
        //println!("{:?}",uniques);

        if uniques.len() <=1 {
            println!("1");
            total_instructions += 1;
            continue;
        }

        let mut build_up: Vec<char> = Vec::new();
        for nb_instructions in uniques.len()..to_match.len()+1{
            build_up = to_match.clone()[0..nb_instructions].to_vec();
            //println!("{:?}", build_up);
            let mut len_validated = nb_instructions;
            while len_validated < to_match.len(){
                if to_match[len_validated] != '?' {
                    if build_up[len_validated % nb_instructions] != '?' {
                        if build_up[len_validated % nb_instructions] != to_match[len_validated] {
                            break
                        }
                    }
                    else {
                        build_up[len_validated % nb_instructions] = to_match[len_validated];
                    }
                }
                len_validated += 1;
            }
            if len_validated == to_match.len() {
                break
            }
        }
        //println!("{:?}", build_up);
        println!("{}", build_up.len());
        total_instructions += build_up.len()

    }
    println!("{}", total_instructions);
}

