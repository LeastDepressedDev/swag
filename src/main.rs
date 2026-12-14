use std::{env::args};

use crate::commands::{deck_command, new_command, print_help};

mod commands;
mod volume;
mod object_loading;

macro_rules! rgx_init {
    ($str_arg:expr) => {
        regex::Regex::new($str_arg).expect("Incorrect initial line")
    };
}

struct ArgReader {
    ops: Vec<(regex::Regex, fn (&regex::Captures))>
}

impl ArgReader {
    pub fn new() -> Self {
        ArgReader { ops: vec![
            (rgx_init!("help"), |_| print_help()),
            (rgx_init!("deck(?<path>.*)"), deck_command),
            // TODO: Implement the named flag
            (rgx_init!(r"new((?<named_flag> --named=(\((?<named_param>.*)\)){0, 1})|(?<force_flag> --force))*(?<path>.*)"), new_command)
        ] }
    }

    pub fn read(&self) {
        let cmd_arg_str = args().skip(1).map(|x| x.trim().to_string()).collect::<Vec<String>>().join(" ");
        let cmd_arg_str = cmd_arg_str.trim();
        
        for (pattern, func) in self.ops.iter() {
            if let Some(rq) = pattern.captures(&cmd_arg_str) {
                func(&rq);
                return;
            }
        }
        println!("Invalid usage! Use help to view help menu");
    }
}

fn main() {
    let reader = ArgReader::new();
    reader.read();
}

