use std::{sync::{Arc, Mutex}};

struct Search {
    search_term: Arc<Mutex<String>>,
    result: Arc<Mutex<Vec<String>>>,
}

impl Search {
    pub fn search(&self, path: &std::path::Path) -> std::io::Result<()>{
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_type = entry.file_type()?;

            if file_type.is_dir() {
                self.search(&entry.path())?;
            }
            else if file_type.is_file() {
                let filename = entry.file_name().to_string_lossy().to_string();
                let term = self.search_term.lock().unwrap();
                if filename.contains(term.as_str()){
                    self.result.lock().unwrap().push(filename);
                }
            }
        }
        Ok(())
    }
}
fn main() {
    let search = Search {
        search_term: Arc::new(Mutex::new("main".to_string())),
        result: Arc::new(Mutex::new(Vec::new())),
    };

    search.search(std::path::Path::new(".")).unwrap();

    for file in search.result.lock().unwrap().iter(){
        println!("{}", file);
    }
}
