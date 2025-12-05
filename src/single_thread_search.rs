use std::cell::RefCell;

pub struct SingleThreadSearch {
    search_term: String,
    result: RefCell<Vec<String>>,
}

impl SingleThreadSearch {
    pub fn new(search_term: &str) -> Self {
        Self {
            search_term: search_term.to_string(),
            result: RefCell::new(Vec::new()),
        }
    }

    pub fn search(&self, path: &std::path::Path) -> std::io::Result<()> {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_type = entry.file_type()?;

            if file_type.is_dir() {
                self.search(&entry.path())?;
            } else if file_type.is_file() {
                let filename = entry.file_name().to_string_lossy().to_string();
                if filename.contains(&self.search_term) {
                    self.result.borrow_mut().push(entry.path().to_string_lossy().to_string());
                }
            }
        }
        Ok(())
    }

    pub fn get_result(&self) -> Vec<String> {
        self.result.borrow().clone()
    }
}
