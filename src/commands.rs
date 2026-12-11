use std::{path::{self, PathBuf}};

use crate::volume::Volume;


/// Requires g[1] to be a string containing a path
fn path_from_capture(g: &regex::Captures) -> PathBuf {
    path::Path::new(&g["path"].trim()).join(".volume")
}

fn write_volume(pth: &path::PathBuf, vol: &Volume) {
    match vol.write(pth) {
       Ok(_) => {println!("Created new .volume")},
       Err(err) => {println!("{}", err)} 
    };
}


//
// Print help
//
pub fn print_help() {
    print!("\
Help menu:
    help - call for help
    deck <arg> - check if the path contains volume descriptor
    new [<flags>] <arg> - creates new volume
        --force => force creates new volume, even if already exists
"
    )
}

//
// Check for volume descriptor
//
pub fn deck_command(g: &regex::Captures) {
    let path = path_from_capture(g);

    if path.exists() {println!("There is a volume")}
    else {println!("There is not volume")}
}

//
// Creates new volume
//
pub fn new_command(g: &regex::Captures) {
    let path = path_from_capture(g);
    let force_flag = g.name("force_flag");

    
    if path.exists() {
        if !force_flag.is_some_and(|_| {
            write_volume(&path, &Volume::new());
            true
        }) {
            println!("Volume already exists. You can use `--force` argument to bypass it");
        }
    } else {
        write_volume(&path, &Volume::new());
    }
}



#[cfg(test)]
mod construct_path_tests {
    use std::path::PathBuf;

use crate::commands::path_from_capture;

    fn deck_pattern() -> String {String::from("deck(?<path>.*)")}

    fn create_regex_group<'a>(pattern: &String, str: &'a String) -> regex::Captures<'a> {
        let pattern = regex::Regex::new(pattern).unwrap();
        return pattern.captures(str).unwrap();
    }

    #[test]
    fn normal_path() {
        let s: String = String::from("deck something_real");
        let grp = create_regex_group(&deck_pattern(), &s);

        let pth = path_from_capture(&grp);
        assert_eq!(pth, PathBuf::from("something_real/.volume"));
    }

    #[test]
    fn empty_path() {
        let s: String = String::from("deck");
        let grp = create_regex_group(&deck_pattern(), &s);

        let pth = path_from_capture(&grp);
        assert_eq!(pth, PathBuf::from(".volume"));
    }

    #[test]
    fn more_than_empty_path() {
        let s: String = String::from("deck      ");
        let grp = create_regex_group(&deck_pattern(), &s);

        let pth = path_from_capture(&grp);
        assert_eq!(pth, PathBuf::from(".volume"));
    }

    #[test]
    fn real_path() {
        let s: String = String::from("deck /home/ldd/something");
        let grp = create_regex_group(&deck_pattern(), &s);

        let pth = path_from_capture(&grp);
        assert_eq!(pth, PathBuf::from("/home/ldd/something/.volume"));
    }

    #[test]
    fn real_path_with_spaces() {
        let s: String = String::from("deck /home/ldd/somet hing");
        let grp = create_regex_group(&deck_pattern(), &s);

        let pth = path_from_capture(&grp);
        assert_eq!(pth, PathBuf::from("/home/ldd/somet hing/.volume"));
    }

    #[test]
    fn root_path() {
        let s: String = String::from("deck /");
        let grp = create_regex_group(&deck_pattern(), &s);

        let pth = path_from_capture(&grp);
        assert_eq!(pth, PathBuf::from("/.volume"));
    }

    #[test]
    fn pwd_path() {
        let s: String = String::from("deck .");
        let grp = create_regex_group(&deck_pattern(), &s);

        let pth = path_from_capture(&grp);
        assert_eq!(pth, PathBuf::from("./.volume"));
    }
}