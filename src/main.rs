use std::{fs::File, io::{self, Read}};

use walkdir::DirEntry;


fn main(){
    println!("Enter Your File Name Which You Are Searching here");
    let mut FileName = String::new();

    io::stdin().read_line(&mut  FileName).expect("Not Found the file here ");
}


