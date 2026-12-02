
fn camel_case(s: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = true;

    for c in s.chars() {
        if c.is_whitespace() {
            capitalize_next = true;
        } else if capitalize_next {
            result.push(c.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            result.push(c.to_ascii_lowercase());
        }
    }

    result
}

// This is a simple file search program in Rust that searches for a specified file name within a given directory and its subdirectories. It uses the `walkdir` crate to traverse the directory tree.
fn search_file(file_name: &str, dir_name: &str) {
    // Check if the directory exists
    if !dir_exists(dir_name) {
        println!("Directory does not exist: {}", dir_name);
        return;
    }
    for entry in walkdir::WalkDir::new(dir_name) {
        let file = match entry {
            Ok(file) => file,
            Err(e) => {
                eprintln!("Error reading entry: {}", e);
                continue;
            }
        };
        if file.path().file_name().unwrap_or_default() == file_name {
            println!("Found file: {}", file.path().display());
        }

    }
    
    // This function checks if a given directory exists. It returns true if the directory exists and false otherwise.
    for entry in walkdir::WalkDir::new(dir_name) {
        let file = match entry {
            Ok(file) => file,
            Err(e) => {
                eprintln!("Error reading entry: {}", e);
                continue;
            }
        };
        if file.path().file_name().unwrap_or_default() == file_name {
            println!("Found file: {}", file.path().display());
        }

    }
}

fn dir_exists(dir_name: &str) -> bool {
    if dir_name.trim().is_empty() {
        return false;
    }
    else if dir_name.trim() == "." {
        return true;
    }
    std::path::Path::new(dir_name).is_dir()
}


fn main(){
    println!("Welcome to the File Search Program! enter the directory name and file name to search for");
   let file_found = false;
   let mut dir_name = String::new();
   let mut file_name = String::new();
    
    std::io::stdin().read_line(&mut  dir_name).expect("Not Found that directory here ");
    println!("Searching in directory: {}", dir_name.trim());
    println!("Enter the file name to search for: ");
    if dir_exists(&dir_name) {
        std::io::stdin().read_line(&mut  file_name).expect("Not Found the file here ");
    let file_names = file_name.trim();
    let dir_names = dir_name.trim();
    println!("searching file wait for a sec {}", file_names);
    search_file(file_names, dir_names);
    if file_found {
        println!("File found: {}", file_names);
    } 
    
    
    
    
    
}
}
       
    



