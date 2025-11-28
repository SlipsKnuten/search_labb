use std::{fs::read_dir, sync::{Arc, Mutex}};

struct Search {
    search_term: Arc<Mutex<String>>,
    result: Arc<Mutex<Vec<String>>>,
}

impl Search {
    pub fn search(&mut self) -> std::io::Result<()>{
        let init_dir = read_dir(".");

        for entry in init_dir? {
            let entry = entry?;
            if entry.file_type()?.is_file(){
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
    let mut search = Search {
        search_term: Arc::new(Mutex::new("Cargo".to_string())),
        result: Arc::new(Mutex::new(Vec::new())),
    };

    search.search().unwrap();

    for file in search.result.lock().unwrap().iter(){
        println!("{}", file);
    }
}
