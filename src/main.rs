fn main(){
    println!("Enter Your File Name Which You Are Searching here");
    let mut file_name = String::new();

    std::io::stdin().read_line(&mut  file_name).expect("Not Found the file here ");
    let file_names = file_name.trim();
    println!("searching file wait for a sec {}", file_names);

    for entry  in walkdir::WalkDir::new("."){
        let file = match entry {
            Ok(file) => file,
            Err(e) => {
                eprintln!("Error reading entry: {}", e);
                continue;
            }
        };
        if file.path().file_name().unwrap_or_default() == file_names {
            println!("Found file: {}", file.path().display());
        }
        else if file.path().file_name().unwrap_or_default() != file_names {
            println!("File Not Found");
        }
      
        
        
    }
    println!("File Searching Completed");
    
}


