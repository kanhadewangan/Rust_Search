#[warn(dead_code)]
fn find_root_dir() -> String {
    let mut current_dir = std::env::current_dir().expect("Failed to get current directory");
    while !current_dir.join("Cargo.toml").exists() {
        if !current_dir.pop() {
            panic!("Could not find root directory");
        }
    }
    current_dir.to_str().unwrap().to_string()
}
// This function takes a file path as input and returns the size of the file in bytes. It uses the `std::fs::metadata` function to retrieve the metadata of the file, and then calls the `len` method on the metadata to get the size of the file.
fn size_of_file(file_path: &str) -> u64 {
    // 0 on error (e.g. broken symlink) instead of panicking
    std::fs::metadata(file_path).map(|m| m.len()).unwrap_or(0)
}

fn file_extension(file_path: &str) -> Option<String> {
    std::path::Path::new(file_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext_str| ext_str.to_string())
}

// This is a simple file search program in Rust that searches for a specified file name within a given directory and its subdirectories. It uses the `walkdir` crate to traverse the directory tree.
fn search_file(file_name: &str, dir_name: &str) {
    // Check if the directory exists
    if !dir_exists(dir_name) {
        println!("Directory does not exist: {}", dir_name);
        return;
    }
    for entry in walkdir::WalkDir::new(dir_name) {
        let _file = match entry {
            Ok(file) => file,
            Err(e) => {
                eprintln!("Error reading entry: {}", e);
                continue;
            }
        };
    }

     check_camel(file_name, dir_name);
    
    file_extension(file_name).map(|ext| println!("File extension: {}", ext));
}

// so i am doing like what if file has camel case or upper case letters so i will convert the file name to lower case and then check if it exists in the directory or not
fn check_camel(file_name:&str , dir_name: &str) {
    let file_name_lower = file_name.to_lowercase();
    for entry in walkdir::WalkDir::new(dir_name) {
        let file = match entry {
            Ok(file) => file,
            Err(e) => {
                eprintln!("Error reading entry: {}", e);
                continue;
            }
        };
        if file.path().file_name().unwrap_or_default().to_string_lossy().to_lowercase() == file_name_lower {
            println!("Found file: {}", file.path().display());
            println!(
                "Size: {} bytes",
                size_of_file(&file.path().to_string_lossy())
            );
    }
    
    } 
}




fn dir_exists(dir_name: &str) -> bool {
    if dir_name.trim().is_empty() {
        return false;
    } else if dir_name.trim() == "." {
        return true;
    } else if dir_name.trim() == "root" {
        return true;
    } else if dir_name.trim() == "home" {
        return true;
    } else if dir_name.trim() == "usr" {
        return true;
    } else if dir_name.trim() == "bin" {
        return true;
    } else if dir_name.trim() == "etc" {
        return true;
    } else if dir_name.trim() == "var" {
        return true;
    } else if dir_name.trim() == "tmp" {
        return true;
    } else if dir_name.trim() == "opt" {
        return true;
    } else if dir_name.trim() == "dev" {
        return true;
    }
    std::path::Path::new(dir_name).is_dir()
}




fn main() {
    println!(
        "Welcome to the File Search Program! enter the directory name and file name to search for"
    );
    let file_found = false;
    let mut dir_name = String::new();
    let mut file_name = String::new();

    std::io::stdin()
        .read_line(&mut dir_name)
        .expect("Not Found that directory here ");
    println!("Searching in directory: {}", dir_name.trim());
    println!("Enter the file name to search for: ");
    if dir_exists(&dir_name) {
        std::io::stdin()
            .read_line(&mut file_name)
            .expect("Not Found the file here ");
        let file_names = file_name.trim();
        let dir_names = dir_name.trim();
        println!("searching file wait for a sec {}", file_names);
        search_file(file_names, dir_names);
        if file_found {
            println!("File found: {}", file_names);
        }
    }
}
